use bevy_app::App;
use minifb::{Key, KeyRepeat, Scale, Window, WindowOptions};
use sop_cutaway::{
    Scene,
    display::{self, Canvas, Controls, HEIGHT, Intent, Page, WIDTH},
    site::SiteKey,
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
#[derive(Clone, Copy)]
enum Input {
    Ward(Intent),
    Site(SiteKey),
}

const KEYS: &[(Key, &str, Input)] = &[
    (Key::E, "e", Input::Site(SiteKey::Door)),
    (Key::P, "p", Input::Site(SiteKey::Project)),
    (Key::Up, "up", Input::Site(SiteKey::North)),
    (Key::Down, "down", Input::Site(SiteKey::South)),
    (Key::Left, "left", Input::Site(SiteKey::West)),
    (Key::Right, "right", Input::Site(SiteKey::East)),
    (Key::W, "w", Input::Ward(Intent::Walk)),
    (Key::S, "s", Input::Ward(Intent::Search)),
    (Key::T, "t", Input::Ward(Intent::Take)),
];

fn tick(
    app: &mut App,
    host: &mut Child,
    input: &mut BufReader<ChildStdout>,
    key: Option<Input>,
) -> Result<(), Box<dyn Error>> {
    if let Some(key) = key {
        let mut controls = app.world_mut().resource_mut::<Controls>();
        match key {
            Input::Ward(intent) => controls.pressed = Some(intent),
            Input::Site(action) => controls.site_key = Some(action),
        }
    }
    app.update();
    if let Some(intent) = app.world().resource::<Controls>().send {
        let pipe = host.stdin.as_mut().ok_or("Missing ward input")?;
        pipe.write_all(&[intent.byte()])?;
        pipe.flush()?;
        app.world_mut().resource_mut::<Page>().0 = read_page(input)?;
        app.update();
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args_os().skip(1);
    let worker = args.next().ok_or("Use tools/run-ward-cutaway.sh")?;
    let mut host = KitchenHost(
        Command::new(worker)
            .arg("--cutaway")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?,
    );
    let mut input = BufReader::new(host.0.stdout.take().ok_or("Missing ward output")?);
    let mut app = display::cutaway(read_page(&mut input)?);
    if let Some(mode) = args.next() {
        if mode != "--replay" {
            return Err("Use --replay followed by cutaway keys".into());
        }
        tick(&mut app, &mut host.0, &mut input, None)?;
        for arg in args {
            let key = KEYS
                .iter()
                .find(|(_, name, _)| arg.to_str() == Some(*name))
                .ok_or("Unknown replay key")?
                .2;
            tick(&mut app, &mut host.0, &mut input, Some(key))?;
        }
        let mut out = io::BufWriter::new(io::stdout().lock());
        write!(out, "P6\n{WIDTH} {HEIGHT}\n255\n")?;
        for pixel in &app.world().resource::<Canvas>().0 {
            out.write_all(&pixel.to_be_bytes()[1..])?;
        }
        out.flush()?;
        return Ok(());
    }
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
        let key = KEYS
            .iter()
            .find(|(key, _, _)| window.is_key_pressed(*key, KeyRepeat::No))
            .map(|(_, _, input)| *input);
        tick(&mut app, &mut host.0, &mut input, key)?;
        window.update_with_buffer(&app.world().resource::<Canvas>().0, WIDTH, HEIGHT)?;
    }
    Ok(())
}
