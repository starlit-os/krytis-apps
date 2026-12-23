//! The GTK4 prompt dialog.
//!
//! On a compositor with wlr-layer-shell (niri, umbriel) it is an overlay layer
//! surface with exclusive keyboard focus, so it can't open behind a fullscreen
//! window and every key goes to it. Elsewhere it falls back to a normal
//! toplevel; its app-id is `krytis-prompter` for a window rule.
//! docs/skills/ui.md § Layer shell.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gtk::{gdk, glib, prelude::*};
use gtk4_layer_shell::{KeyboardMode, Layer, LayerShell};
use zeroize::Zeroizing;

use crate::theme::Look;
use crate::ui::{Answer, PromptKind, PromptRequest, PromptUi, Reply, password_strength};

#[derive(Default)]
pub struct GtkUi {
    dialog: RefCell<Option<Rc<Dialog>>>,
    /// Added to the display once; its CSS is reloaded for each new session, so
    /// a changed noctalia setting applies to the next prompt.
    style: RefCell<Option<gtk::CssProvider>>,
}

impl GtkUi {
    pub fn new() -> Self {
        Self::default()
    }

    fn provider(&self) -> gtk::CssProvider {
        let mut style = self.style.borrow_mut();
        style
            .get_or_insert_with(|| {
                let provider = gtk::CssProvider::new();
                if let Some(display) = gdk::Display::default() {
                    gtk::style_context_add_provider_for_display(
                        &display,
                        &provider,
                        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
                    );
                }
                provider
            })
            .clone()
    }
}

impl PromptUi for GtkUi {
    fn prompt(&self, request: &PromptRequest, reply: Reply) {
        let dialog =
            self.dialog.borrow_mut().get_or_insert_with(|| Dialog::build(Look::load(), self.provider())).clone();
        dialog.show(request, reply);
    }

    fn close(&self) {
        if let Some(dialog) = self.dialog.borrow_mut().take() {
            dialog.reply.borrow_mut().take();
            dialog.window.destroy();
        }
    }
}

struct Dialog {
    window: gtk::Window,
    content: gtk::Box,
    header: gtk::Box,
    icon: gtk::Image,
    texts: gtk::Box,
    buttons: gtk::Box,
    heading: gtk::Label,
    description: gtk::Label,
    warning: gtk::Label,
    password: gtk::PasswordEntry,
    confirm: gtk::PasswordEntry,
    strength: gtk::LevelBar,
    choice: gtk::CheckButton,
    cancel: gtk::Button,
    ok: gtk::Button,
    kind: RefCell<PromptKind>,
    password_new: RefCell<bool>,
    has_choice: RefCell<bool>,
    reply: RefCell<Option<Reply>>,
    look: Look,
    style: gtk::CssProvider,
    /// The scale in use: `look.ui_scale`, or less on a screen too small for it.
    scale: Cell<f64>,
    /// The latest `fit`; an older one still waiting for a frame stops.
    fit_run: Cell<u32>,
    /// How often `fit` may still raise the scale for this prompt, so a dialog on
    /// the edge of two screens can't grow and shrink forever.
    raises: Cell<u8>,
    /// The screens the surface is on, once the compositor has placed it. More than
    /// one means it is too large for its own and spills onto a neighbour.
    monitors: RefCell<Vec<gdk::Monitor>>,
}

impl Dialog {
    fn build(look: Look, style: gtk::CssProvider) -> Rc<Self> {
        let window = gtk::Window::builder().resizable(false).css_classes(["krytis-prompter"]).build();
        if gtk4_layer_shell::is_supported() {
            window.init_layer_shell();
            window.set_layer(Layer::Overlay);
            window.set_keyboard_mode(KeyboardMode::Exclusive);
            window.set_namespace(Some("krytis-prompter"));
        } else {
            window.add_css_class("toplevel");
            window.set_modal(true);
        }

        let content = gtk::Box::builder().orientation(gtk::Orientation::Vertical).css_classes(["card"]).build();
        let header = gtk::Box::builder().build();
        let icon = gtk::Image::builder().icon_name("dialog-password-symbolic").valign(gtk::Align::Start).build();
        let texts = gtk::Box::builder().orientation(gtk::Orientation::Vertical).hexpand(true).build();
        let label =
            |class: &str| gtk::Label::builder().wrap(true).xalign(0.0).max_width_chars(48).css_classes([class]).build();
        let heading = label("heading");
        let description = label("body");
        let warning = label("warning");
        texts.append(&heading);
        texts.append(&description);
        header.append(&icon);
        header.append(&texts);

        let password = gtk::PasswordEntry::builder().show_peek_icon(true).build();
        let confirm = gtk::PasswordEntry::builder().show_peek_icon(true).placeholder_text("Confirm password").build();
        let strength = gtk::LevelBar::builder().min_value(0.0).max_value(5.0).mode(gtk::LevelBarMode::Discrete).build();
        let choice = gtk::CheckButton::new();
        let buttons = gtk::Box::builder().halign(gtk::Align::End).build();
        let cancel = gtk::Button::new();
        let ok = gtk::Button::builder().css_classes(["suggested-action"]).build();
        buttons.append(&cancel);
        buttons.append(&ok);

        for w in [header.upcast_ref::<gtk::Widget>(), warning.upcast_ref(), password.upcast_ref(), confirm.upcast_ref()]
        {
            content.append(w);
        }
        for w in [strength.upcast_ref::<gtk::Widget>(), choice.upcast_ref(), buttons.upcast_ref()] {
            content.append(w);
        }
        window.set_child(Some(&content));

        let dialog = Rc::new(Self {
            window,
            content,
            header,
            icon,
            texts,
            buttons,
            heading,
            description,
            warning,
            password,
            confirm,
            strength,
            choice,
            cancel,
            ok,
            kind: RefCell::new(PromptKind::Password),
            password_new: RefCell::new(false),
            has_choice: RefCell::new(false),
            reply: RefCell::new(None),
            scale: Cell::new(look.ui_scale),
            fit_run: Cell::new(0),
            look,
            style,
            raises: Cell::new(0),
            monitors: RefCell::default(),
        });
        // A guess from a typical prompt's size, so that it opens within the smallest
        // screen; `fit` then measures it on the screen it is really on.
        dialog.apply_scale(dialog.look.fitted_scale(1.0, (460, 420), dialog.screen()));
        dialog.connect();
        dialog
    }

    fn connect(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        let on = move |f: fn(&Rc<Dialog>)| {
            let weak = weak.clone();
            move || {
                if let Some(d) = weak.upgrade() {
                    f(&d);
                }
            }
        };
        let submit = on(Dialog::submit);
        self.ok.connect_clicked(move |_| submit());
        let submit = on(Dialog::submit);
        self.password.connect_activate(move |_| submit());
        let submit = on(Dialog::submit);
        self.confirm.connect_activate(move |_| submit());
        let cancel = on(Dialog::cancel);
        self.cancel.connect_clicked(move |_| cancel());
        let changed = on(Dialog::password_changed);
        self.password.connect_changed(move |_| changed());

        let weak = Rc::downgrade(self);
        self.window.connect_realize(move |window| {
            let weak = weak.clone();
            let Some(surface) = window.surface() else { return };
            // Not from inside the surface's own event.
            let moved = move |monitor: &gdk::Monitor, entered: bool| {
                let (weak, monitor) = (weak.clone(), monitor.clone());
                glib::idle_add_local_once(move || {
                    let Some(dialog) = weak.upgrade() else { return };
                    let mut monitors = dialog.monitors.borrow_mut();
                    monitors.retain(|m| *m != monitor);
                    if entered {
                        monitors.push(monitor);
                    }
                    drop(monitors);
                    dialog.fit();
                });
            };
            let left = moved.clone();
            surface.connect_enter_monitor(move |_, monitor| moved(monitor, true));
            surface.connect_leave_monitor(move |_, monitor| left(monitor, false));
        });

        let cancel = on(Dialog::cancel);
        let keys = gtk::EventControllerKey::new();
        keys.connect_key_pressed(move |_, key, _, _| {
            if key == gdk::Key::Escape {
                cancel();
                glib::Propagation::Stop
            } else {
                glib::Propagation::Proceed
            }
        });
        self.window.add_controller(keys);
        let cancel = on(Dialog::cancel);
        self.window.connect_close_request(move |_| {
            cancel();
            glib::Propagation::Stop
        });
    }

    /// Applies noctalia's look at `scale`: the stylesheet, and the lengths CSS
    /// can't set.
    fn apply_scale(&self, scale: f64) {
        self.scale.set(scale);
        let look = Look { ui_scale: scale, ..self.look.clone() };
        self.style.load_from_data(&look.css());
        // On a layer surface the width includes the card's margin, 32 on each
        // side: a 396 card.
        let width = if self.window.is_layer_window() { 460 } else { 420 };
        self.window.set_default_size(look.px(width), -1);
        self.icon.set_pixel_size(look.px(32));
        self.content.set_spacing(look.px(12));
        self.header.set_spacing(look.px(12));
        self.texts.set_spacing(look.px(4));
        self.buttons.set_spacing(look.px(8));
    }

    /// Lowers the scale if the dialog, with its current texts, is larger than the
    /// screen, so no field or button is cut off. docs/skills/ui.md § Theming.
    ///
    /// GTK applies a stylesheet during the next frame's layout, and measures with
    /// the old one until then, so each measurement waits for a whole frame.
    fn fit(self: &Rc<Self>) {
        let run = self.fit_run.get().wrapping_add(1);
        self.fit_run.set(run);
        let weak = Rc::downgrade(self);
        let ticks = Cell::new(0);
        self.window.add_tick_callback(move |_, _| {
            let Some(dialog) = weak.upgrade().filter(|d| d.fit_run.get() == run) else {
                return glib::ControlFlow::Break;
            };
            let tick = ticks.get() + 1;
            ticks.set(tick);
            if tick % 2 == 1 {
                return glib::ControlFlow::Continue;
            }
            let current = dialog.scale.get();
            let scale = dialog.look.fitted_scale(current, dialog.size(), dialog.screen());
            // Only the first pass may raise the scale (shorter texts, a larger
            // screen); the rest correct for text wrapping, which isn't linear.
            if scale < current || (tick == 2 && scale > current && dialog.raises.get() > 0) {
                if scale > current {
                    dialog.raises.set(dialog.raises.get() - 1);
                }
                dialog.apply_scale(scale);
                if tick < 10 {
                    return glib::ControlFlow::Continue;
                }
            }
            glib::ControlFlow::Break
        });
    }

    /// The size the window will ask for.
    fn size(&self) -> (i32, i32) {
        let (min_width, ..) = self.content.measure(gtk::Orientation::Horizontal, -1);
        let width = min_width.max(self.window.default_width());
        let (_, height, ..) = self.content.measure(gtk::Orientation::Vertical, width);
        (width, height)
    }

    /// The size of the screen the dialog is on, or the smallest of all screens until
    /// the compositor has placed the surface on one.
    fn screen(&self) -> (i32, i32) {
        let mut monitors = self.monitors.borrow().clone();
        if monitors.is_empty() {
            monitors =
                WidgetExt::display(&self.window).monitors().iter::<gdk::Monitor>().filter_map(Result::ok).collect();
        }
        monitors
            .iter()
            .map(|m| (m.geometry().width(), m.geometry().height()))
            .reduce(|a, b| (a.0.min(b.0), a.1.min(b.1)))
            .unwrap_or_default()
    }

    fn show(self: &Rc<Self>, request: &PromptRequest, reply: Reply) {
        let props = &request.props;
        let password = request.kind == PromptKind::Password;
        *self.kind.borrow_mut() = request.kind;
        *self.password_new.borrow_mut() = password && props.password_new;
        *self.has_choice.borrow_mut() = props.choice_label.is_some();
        *self.reply.borrow_mut() = Some(reply);

        self.window.set_title(Some(props.title.as_deref().unwrap_or("Authentication required")));
        // gcr's own dialog shows `message` as the heading and `description`
        // under it; the title is the window title.
        self.heading.set_text(props.message.as_deref().or(props.title.as_deref()).unwrap_or("Authentication required"));
        set_optional(&self.description, props.description.as_deref());
        set_optional(&self.warning, props.warning.as_deref());
        self.password.set_visible(password);
        self.password.set_text("");
        self.password.set_placeholder_text(Some(if props.password_new { "New password" } else { "Password" }));
        self.confirm.set_visible(password && props.password_new);
        self.confirm.set_text("");
        self.strength.set_visible(password && props.password_new);
        self.strength.set_value(0.0);
        self.choice.set_label(props.choice_label.as_deref());
        self.choice.set_visible(props.choice_label.is_some());
        self.choice.set_active(props.choice_chosen);
        self.cancel.set_label(props.cancel_label.as_deref().unwrap_or("Cancel"));
        self.ok.set_label(props.continue_label.as_deref().unwrap_or("Continue"));
        self.content.set_sensitive(true);
        self.raises.set(3);
        self.fit();
        self.window.present();
        if password {
            self.password.grab_focus();
        } else {
            self.ok.grab_focus();
        }
    }

    fn password_changed(self: &Rc<Self>) {
        self.strength.set_value(f64::from(password_strength(&self.password.text())));
    }

    fn submit(self: &Rc<Self>) {
        if self.reply.borrow().is_none() {
            return;
        }
        let choice_chosen = *self.has_choice.borrow() && self.choice.is_active();
        let answer = match *self.kind.borrow() {
            PromptKind::Confirm => Answer::Confirm { choice_chosen },
            PromptKind::Password => {
                let secret = Zeroizing::new(self.password.text().to_string());
                if *self.password_new.borrow() && *secret != self.confirm.text().as_str() {
                    set_optional(&self.warning, Some("The passwords do not match."));
                    self.fit();
                    self.confirm.grab_focus();
                    return;
                }
                Answer::Password { secret, choice_chosen }
            }
        };
        self.finish(answer);
    }

    fn cancel(self: &Rc<Self>) {
        self.finish(Answer::Cancel);
    }

    /// Answers once, clears the entries, and greys the dialog out until the
    /// caller prompts again (a wrong password) or stops.
    fn finish(&self, answer: Answer) {
        let Some(reply) = self.reply.borrow_mut().take() else { return };
        self.password.set_text("");
        self.confirm.set_text("");
        self.content.set_sensitive(false);
        reply(answer);
    }
}

fn set_optional(label: &gtk::Label, text: Option<&str>) {
    label.set_text(text.unwrap_or_default());
    label.set_visible(text.is_some());
}
