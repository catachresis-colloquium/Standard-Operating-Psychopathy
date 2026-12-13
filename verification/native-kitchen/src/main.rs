//! Run under a private X11 display, window manager and session bus, with AT-SPI enabled.
use atspi_common::{Role, State};
use sha2::{Digest, Sha256};
use std::{
    error::Error,
    fs, io,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};
use zbus::{
    blocking::{Connection, Proxy, connection::Builder},
    zvariant::OwnedObjectPath,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const ACCESS: &str = "org.a11y.atspi.Accessible";
const ROOT: &str = "/org/a11y/atspi/accessible/root";
const SEARCH: &str = "Search the tin";
const TAKE: &str = "Take the key";
const UNLOCK: &str = "Unlock the pantry";

#[derive(Clone)]
struct Node(String, OwnedObjectPath);
impl Node {
    fn proxy<'a>(&'a self, bus: &'a Connection, iface: &'static str) -> Result<Proxy<'a>> {
        Ok(Proxy::new(bus, self.0.as_str(), self.1.as_str(), iface)?)
    }
    fn children(&self, bus: &Connection) -> Result<Vec<Node>> {
        let refs: Vec<(String, OwnedObjectPath)> =
            self.proxy(bus, ACCESS)?.call("GetChildren", &())?;
        Ok(refs.into_iter().map(|(n, p)| Node(n, p)).collect())
    }
    fn visible(&self, bus: &Connection) -> Result<Vec<Row>> {
        let mut stack = vec![self.clone()];
        let mut rows = Vec::new();
        while let Some(node) = stack.pop() {
            let mut children = node.children(bus)?;
            children.reverse();
            stack.extend(children);
            let proxy = node.proxy(bus, ACCESS)?;
            let words: Vec<u32> = proxy.call("GetState", &())?;
            let [lo, hi] = words.as_slice() else {
                return Err("invalid AT-SPI state set".into());
            };
            let states = u64::from(*lo) | (u64::from(*hi) << 32);
            if states & State::Showing as u64 == 0 {
                continue;
            }
            let name: String = proxy.get_property("Name")?;
            let role: u32 = proxy.call("GetRole", &())?;
            let interfaces: Vec<String> = proxy.call("GetInterfaces", &())?;
            let text = if interfaces.iter().any(|s| s == "org.a11y.atspi.Text") {
                node.proxy(bus, "org.a11y.atspi.Text")?
                    .call("GetText", &(0i32, -1i32))?
            } else {
                String::new()
            };
            drop(proxy);
            rows.push(Row {
                node,
                states,
                name,
                role,
                text,
            });
        }
        Ok(rows)
    }
}
struct Row {
    node: Node,
    states: u64,
    name: String,
    role: u32,
    text: String,
}
struct App<'a> {
    bus: &'a Connection,
    root: Node,
}
impl App<'_> {
    fn rows(&self) -> Result<Vec<Row>> {
        self.root.visible(self.bus)
    }
    fn named(&self, name: &str) -> Result<Option<Row>> {
        Ok(self.rows()?.into_iter().find(|r| r.name == name))
    }
    fn state(&self, name: &str, flag: State) -> Result<bool> {
        Ok(self
            .named(name)?
            .is_some_and(|r| r.states & flag as u64 != 0))
    }
    fn wait_state(&self, name: &str, flag: State) -> Result<()> {
        wait(name, || Ok(self.state(name, flag)?.then_some(())))
    }
    fn focus(&self, name: &str) -> Result<()> {
        for _ in 0..12 {
            if self.state(name, State::Focused)? {
                return Ok(());
            }
            key("Tab")?;
            pause();
        }
        Err(format!("Tab did not reach {name}").into())
    }
    fn switch(&self, mode: &str) -> Result<()> {
        for name in ["Transmute", mode] {
            let row = wait(name, || self.named(name))?;
            if name == mode
                && (self.named("Command line (CLI)")?.is_some() || self.named("PanLL")?.is_some())
            {
                return Err("unexpected mode in chooser".into());
            }
            let ok: bool = row
                .node
                .proxy(self.bus, "org.a11y.atspi.Action")?
                .call("DoAction", &(0i32,))?;
            if !ok {
                return Err(format!("chooser refused {name}").into());
            }
        }
        Ok(())
    }
    fn scene(&self, text: bool) -> Result<Node> {
        wait("mode scene", || {
            Ok(self
                .rows()?
                .into_iter()
                .find(|r| {
                    if text {
                        r.text.trim() == "Biscuit tin · Pantry locked"
                    } else {
                        r.role == Role::Image as u32 && r.name.starts_with("Kitchen.")
                    }
                })
                .map(|r| r.node))
        })
    }
    fn snapshot(&self, text: bool) -> Result<Snapshot> {
        let scene = self.scene(text)?;
        let (x, y, w, h): (i32, i32, i32, i32) = scene
            .proxy(self.bus, "org.a11y.atspi.Component")?
            .call("GetExtents", &(0u32,))?;
        if x < 0 || y < 0 || w <= 20 || h <= 5 {
            return Err("invalid observable scene bounds".into());
        }
        let size = format!("{w}x{h}+{x}+{y}");
        let mut previous = Vec::new();
        let mut count = 0;
        let pixels = wait("three stable painted frames", || {
            let out = Command::new("import")
                .args(["-window", "root", "-crop", &size, "-depth", "8", "rgb:-"])
                .output()?;
            let image = out.stdout;
            if !out.status.success() || image.len() != w as usize * h as usize * 3 {
                return Err("could not capture the X11 scene".into());
            }
            let painted = if text {
                let colors = |color: [u8; 3]| {
                    image
                        .as_chunks::<3>()
                        .0
                        .iter()
                        .filter(|p| **p == color)
                        .count()
                };
                colors([21, 23, 25]) >= w as usize && colors([231, 233, 237]) >= 5
            } else {
                let i = (((h * 95 / 230) * w + w * 369 / 460) * 3) as usize;
                image[i..i + 3] == [118, 91, 60]
            };
            if !painted {
                count = 0;
                return Ok(None);
            }
            count = if previous == image { count + 1 } else { 1 };
            previous = image;
            Ok((count >= 3).then(|| format!("{:x}", Sha256::digest(&previous))))
        })?;
        let doc = self
            .rows()?
            .into_iter()
            .find(|r| r.role == Role::DocumentWeb as u32)
            .ok_or("no visible web document")?;
        let labels = doc
            .node
            .visible(self.bus)?
            .into_iter()
            .map(|r| (r.role, r.name, r.text))
            .collect();
        Ok(Snapshot {
            width: w,
            height: h,
            pixels,
            labels,
        })
    }
}
#[derive(Debug, PartialEq)]
struct Snapshot {
    width: i32,
    height: i32,
    pixels: String,
    labels: Vec<(u32, String, String)>,
}
fn pause() {
    thread::sleep(Duration::from_millis(120))
}
fn wait<T>(label: &str, mut f: impl FnMut() -> Result<Option<T>>) -> Result<T> {
    let end = Instant::now() + Duration::from_secs(12);
    let mut latest = String::new();
    while Instant::now() < end {
        match f() {
            Ok(Some(value)) => return Ok(value),
            Ok(None) => {}
            Err(e) => latest = e.to_string(),
        }
        pause();
    }
    Err(format!("timed out waiting for {label}: {latest}").into())
}
fn xdo(args: &[&str]) -> Result<String> {
    let o = Command::new("timeout")
        .arg("5")
        .arg("xdotool")
        .args(args)
        .output()?;
    if !o.status.success() {
        return Err("xdotool operation failed".into());
    }
    Ok(String::from_utf8(o.stdout)?)
}
fn key(name: &str) -> Result<()> {
    xdo(&["key", "--clearmodifiers", name])?;
    Ok(())
}
fn child_pid(parent: u32, path: &Path) -> Result<Option<u32>> {
    let kids = fs::read_to_string(format!("/proc/{parent}/task/{parent}/children"))?;
    for pid in kids.split_whitespace() {
        if fs::read_link(format!("/proc/{pid}/exe")).ok().as_deref() == Some(path) {
            return Ok(Some(pid.parse()?));
        }
    }
    Ok(None)
}
struct Launcher(Option<Child>);
impl Drop for Launcher {
    fn drop(&mut self) {
        if let Some(c) = self.0.as_mut() {
            let _ = Command::new("kill")
                .args(["-TERM", &c.id().to_string()])
                .status();
            let _ = c.wait();
        }
    }
}
fn run(bus: &Connection, repo: &Path, host: &Path, drawer: bool) -> Result<[Snapshot; 2]> {
    let mut cmd = Command::new("bash");
    cmd.arg(repo.join("tools/run-ward-kitchen-gossamer.sh"))
        .arg(host);
    if drawer {
        cmd.arg("--drawer");
    }
    let mut proc = Launcher(Some(
        cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?,
    ));
    let child = proc.0.as_mut().ok_or("launcher")?;
    let parent = child.id();
    let pid = wait("native host", || child_pid(parent, host))?;
    let worker = repo.join("target/debug/sop-ward").canonicalize()?;
    let ward = wait("Rust child", || child_pid(parent, &worker))?;
    let dbus = Proxy::new(
        bus,
        "org.freedesktop.DBus",
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
    )?;
    let desktop = Node("org.a11y.atspi.Registry".into(), ROOT.try_into()?);
    let root = wait("host accessibility application", || {
        for n in desktop.children(bus)? {
            let p: u32 = dbus.call("GetConnectionUnixProcessID", &(n.0.as_str(),))?;
            if p == pid {
                return Ok(Some(n));
            }
        }
        Ok(None)
    })?;
    let app = App { bus, root };
    app.wait_state(SEARCH, State::Sensitive)?;
    let windows = xdo(&[
        "search",
        "--onlyvisible",
        "--pid",
        &pid.to_string(),
        "--name",
        "Live Kitchen",
    ])?;
    xdo(&[
        "windowactivate",
        "--sync",
        windows.lines().next().ok_or("no live window")?,
    ])?;
    let gui = app.snapshot(false)?;
    app.switch("Text (TUI)")?;
    let text = app.snapshot(true)?;
    app.switch("Graphical (GUI)")?;
    app.scene(false)?;
    app.focus(SEARCH)?;
    key("space")?;
    if drawer {
        wait("empty tin", || {
            Ok(app
                .rows()?
                .iter()
                .any(|r| r.text.contains("there was no key behind the tin"))
                .then_some(()))
        })?;
        if !Command::new("kill")
            .args(["-TERM", &ward.to_string()])
            .status()?
            .success()
        {
            return Err("worker teardown failed".into());
        }
    } else {
        app.wait_state(TAKE, State::Sensitive)?;
        app.switch("Text (TUI)")?;
        app.scene(true)?;
        app.focus(TAKE)?;
        key("Return")?;
        app.wait_state(UNLOCK, State::Focused)?;
        app.switch("Graphical (GUI)")?;
        app.scene(false)?;
        app.wait_state(UNLOCK, State::Focused)?;
        if child_pid(parent, host)? != Some(pid) || child_pid(parent, &worker)? != Some(ward) {
            return Err("session children changed".into());
        }
        assert!(
            app.rows()?
                .iter()
                .any(|r| r.text.contains("You took the pantry key."))
        );
        key("Return")?;
        wait("unlocked GUI pantry", || {
            app.named("Kitchen. Pantry unlocked.")
        })?;
        key("Alt+F4")?;
    }
    wait("launcher exit", || Ok(child.try_wait()?))?;
    let out = proc.0.take().unwrap().wait_with_output()?;
    if out.status.code() != Some(i32::from(drawer))
        || !out.stdout.is_empty()
        || String::from_utf8_lossy(&out.stderr).contains("http://")
    {
        return Err("unexpected launcher result or visible handoff".into());
    }
    for id in [pid, ward] {
        if Path::new(&format!("/proc/{id}")).exists() {
            return Err("child survived launcher".into());
        }
    }
    Ok([gui, text])
}
fn main() -> Result<()> {
    let host = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or(io::Error::other("supply the native host executable"))?,
    )
    .canonicalize()?;
    let repo = std::env::current_dir()?.canonicalize()?;
    let session = Connection::session()?;
    let address: String = Proxy::new(&session, "org.a11y.Bus", "/org/a11y/bus", "org.a11y.Bus")?
        .call("GetAddress", &())?;
    let bus = Builder::address(address.as_str())?.build()?;
    let tin = run(&bus, &repo, &host, false)?;
    let drawer = run(&bus, &repo, &host, true)?;
    for ((mode, a), b) in ["GUI", "Text"].into_iter().zip(tin).zip(drawer) {
        if a != b {
            return Err(format!("{mode} hidden openings differed").into());
        }
        println!(
            "{mode}: {}x{} {}, {} visible accessibility nodes",
            a.width,
            a.height,
            a.pixels,
            a.labels.len()
        );
    }
    println!(
        "Keyboard Search / Text Take / GUI Unlock, same children and both teardown directions passed."
    );
    Ok(())
}
