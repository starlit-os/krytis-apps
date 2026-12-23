mod common;

use std::{
    io::Read,
    process::{Child, Command, Stdio},
    thread::sleep,
    time::Duration,
};

use common::Bus;

struct Kill(Child);

impl Drop for Kill {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// The real binary on a display GTK can open but that has no wlr-layer-shell:
/// GTK's own Broadway server.
#[test]
fn exits_with_an_error_without_layer_shell() {
    let bus = Bus::start();
    let runtime = std::env::temp_dir().join(format!("krytis-prompter-broadway-{}", std::process::id()));
    std::fs::create_dir_all(&runtime).unwrap();
    let _server = Kill(
        Command::new("gtk4-broadwayd")
            .arg(format!("--unixsocket={}", runtime.join("http").display()))
            .arg(":5")
            .env("XDG_RUNTIME_DIR", &runtime)
            .stdout(Stdio::null())
            .spawn()
            .expect("gtk4-broadwayd must be on PATH"),
    );
    // broadwayd's display :5 listens on broadway6.socket.
    let socket = runtime.join("broadway6.socket");
    assert!(
        (0..100).any(|_| socket.exists() || {
            sleep(Duration::from_millis(50));
            false
        }),
        "no {socket:?}"
    );

    let mut daemon = Kill(
        Command::new(env!("CARGO_BIN_EXE_krytis-prompter"))
            .env("DBUS_SESSION_BUS_ADDRESS", &bus.address)
            .env("XDG_RUNTIME_DIR", &runtime)
            .env("GDK_BACKEND", "broadway")
            .env("BROADWAY_DISPLAY", ":5")
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let status = (0..100).find_map(|_| {
        sleep(Duration::from_millis(50));
        daemon.0.try_wait().unwrap()
    });
    let _ = daemon.0.kill();
    let mut stderr = String::new();
    daemon.0.stderr.take().unwrap().read_to_string(&mut stderr).unwrap();
    let _ = std::fs::remove_dir_all(&runtime);

    let status = status.unwrap_or_else(|| panic!("the daemon kept running; stderr: {stderr}"));
    assert_eq!(status.code(), Some(1), "stderr: {stderr}");
    assert!(stderr.contains("wlr-layer-shell"), "stderr: {stderr}");
}
