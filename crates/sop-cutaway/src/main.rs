use minifb::{Key, KeyRepeat, Scale, Window, WindowOptions};
use sop_cutaway::{
    Scene,
    display::{self, Canvas, Controls, HEIGHT, Intent, Page, WIDTH},
};
use std::{
    error::Error,
    io::{self, BufRead, BufReader, Write},
    process::{Child, ChildStdout, Command, Stdio},
};

struct KitchenHost(Child);
impl Drop for KitchenHost {
    fn drop(&mut self) {
        drop(self.0.stdin.take());
        let _ = self.0.wait();
    }
}
fn read_page(input: &mut BufReader<ChildStdout>) -> Result<Scene, Box<dyn Error>> {
    let mut line = String::new();
    if input.read_line(&mut line)? == 0 {
        return Err(io::Error::other("Ward session closed").into());
    }
    Scene::decode(&line).map_err(Into::into)
}
fn main() -> Result<(), Box<dyn Error>> {
    let worker = std::env::args_os()
        .nth(1)
        .ok_or("Use tools/run-ward-cutaway.sh")?;
    let mut host = KitchenHost(
        Command::new(worker)
            .arg("--cutaway")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?,
    );
    let mut input = BufReader::new(host.0.stdout.take().ok_or("Missing ward output")?);
    let mut app = display::cutaway(read_page(&mut input)?);
    let mut window = Window::new(
        "St Gabriel's | Dennis | Ward 4",
        WIDTH,
        HEIGHT,
        WindowOptions {
            scale: Scale::X2,
            ..WindowOptions::default()
        },
    )?;
    window.set_target_fps(30);
    while window.is_open() && !window.is_key_down(Key::Escape) {
        let pressed = [
            (Key::W, Intent::Walk),
            (Key::S, Intent::Search),
            (Key::T, Intent::Take),
        ]
        .into_iter()
        .find(|(key, _)| window.is_key_pressed(*key, KeyRepeat::No))
        .map(|(_, intent)| intent);
        app.world_mut().resource_mut::<Controls>().pressed = pressed;
        app.update();
        if let Some(intent) = app.world().resource::<Controls>().send {
            let pipe = host.0.stdin.as_mut().ok_or("Missing ward input")?;
            pipe.write_all(&[intent.byte()])?;
            pipe.flush()?;
            app.world_mut().resource_mut::<Page>().0 = read_page(&mut input)?;
            app.update();
        }
        window.update_with_buffer(&app.world().resource::<Canvas>().0, WIDTH, HEIGHT)?;
    }
    Ok(())
}
