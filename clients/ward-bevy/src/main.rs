use bevy::{prelude::*, sprite::Anchor};
use sop_ward::{Action, Finding, Opening, Request, Room, Seat, Session, Spot, View};

mod site;
use site::{Place, Projection, doorway_cell, doorway_destination, tile_position};

const SITE_W: u8 = 18;
const SITE_H: u8 = 12;
const WARD_W: u8 = 12;
const WARD_H: u8 = 8;

fn main() {
    let seat = Seat::Margaret;
    let session = Session::new(Opening::default());
    let initial_view = session.view(seat);

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "St Gabriel's · ward and grounds".to_owned(),
                resolution: (1440, 900).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(LocalHost { session, seat })
        .insert_resource(ReleasedView(initial_view))
        .insert_resource(MapState::default())
        .add_systems(Startup, setup)
        .add_systems(Update, (controls, redraw_scene, update_hud).chain())
        .run();
}

/// This is the only system group allowed to hold Session. Rendering systems
/// receive the selected seat's View, never the journal, other seat, or key.
#[derive(Resource)]
struct LocalHost {
    session: Session,
    seat: Seat,
}

#[derive(Resource)]
struct ReleasedView(View);

#[derive(Resource)]
struct MapState {
    place: Place,
    projection: Projection,
}

impl Default for MapState {
    fn default() -> Self {
        Self {
            place: Place::Grounds,
            projection: Projection::TopDown,
        }
    }
}

#[derive(Component)]
struct SceneEntity;

#[derive(Component)]
struct Hud;

#[derive(Resource)]
struct Palette {
    diamond: Handle<Mesh>,
    square: Handle<Mesh>,
    circle: Handle<Mesh>,
    grass: Handle<ColorMaterial>,
    path: Handle<ColorMaterial>,
    road: Handle<ColorMaterial>,
    building: Handle<ColorMaterial>,
    wall: Handle<ColorMaterial>,
    floor: Handle<ColorMaterial>,
    fixture: Handle<ColorMaterial>,
    door_closed: Handle<ColorMaterial>,
    door_open: Handle<ColorMaterial>,
    note: Handle<ColorMaterial>,
    actor: Handle<ColorMaterial>,
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn(Camera2d);
    commands.spawn((
        Text2d::new("St Gabriel's"),
        TextFont {
            font_size: 18.0,
            ..default()
        },
        TextColor(Color::srgb(0.95, 0.9, 0.78)),
        Anchor::TopLeft,
        Transform::from_xyz(-690.0, 415.0, 100.0),
        Hud,
    ));
    commands.insert_resource(Palette {
        diamond: meshes.add(Rhombus::new(64.0, 32.0)),
        square: meshes.add(Rectangle::new(36.0, 36.0)),
        circle: meshes.add(Circle::new(10.0)),
        grass: materials.add(Color::srgb(0.18, 0.28, 0.22)),
        path: materials.add(Color::srgb(0.48, 0.43, 0.34)),
        road: materials.add(Color::srgb(0.16, 0.18, 0.21)),
        building: materials.add(Color::srgb(0.43, 0.37, 0.34)),
        wall: materials.add(Color::srgb(0.34, 0.36, 0.38)),
        floor: materials.add(Color::srgb(0.36, 0.39, 0.38)),
        fixture: materials.add(Color::srgb(0.63, 0.55, 0.39)),
        door_closed: materials.add(Color::srgb(0.55, 0.32, 0.19)),
        door_open: materials.add(Color::srgb(0.31, 0.52, 0.40)),
        note: materials.add(Color::srgb(0.82, 0.72, 0.49)),
        actor: materials.add(Color::srgb(0.98, 0.79, 0.38)),
    });
}

fn controls(
    keys: Res<ButtonInput<KeyCode>>,
    mut map: ResMut<MapState>,
    mut host: ResMut<LocalHost>,
    mut released: ResMut<ReleasedView>,
) {
    if keys.just_pressed(KeyCode::KeyT) {
        map.projection = match map.projection {
            Projection::TopDown => Projection::Isometric,
            Projection::Isometric => Projection::TopDown,
        };
    }
    if keys.just_pressed(KeyCode::KeyE) {
        map.place = doorway_destination(map.place);
    }
    if map.place != Place::WardCutaway {
        return;
    }

    let index = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
    ]
    .iter()
    .position(|key| keys.just_pressed(*key));
    let Some(index) = index else { return };

    let current = host.session.view(host.seat);
    let Some(action) = current.actions.get(index).copied() else {
        return;
    };
    let request = Request {
        seat: host.seat,
        number: current.next,
        action,
    };
    if host.session.submit(request).is_ok() {
        released.0 = host.session.view(host.seat);
    }
}

fn redraw_scene(
    mut commands: Commands,
    map: Res<MapState>,
    released: Res<ReleasedView>,
    existing: Query<Entity, With<SceneEntity>>,
    palette: Res<Palette>,
) {
    if !map.is_changed() && !released.is_changed() {
        return;
    }
    for entity in &existing {
        commands.entity(entity).despawn();
    }
    match map.place {
        Place::Grounds => draw_grounds(&mut commands, &palette, map.projection),
        Place::WardCutaway => draw_ward(&mut commands, &palette, map.projection, &released.0),
    }
}

fn draw_grounds(commands: &mut Commands, palette: &Palette, projection: Projection) {
    for y in 0..SITE_H {
        for x in 0..SITE_W {
            let road = y >= 9;
            let building = (3..=13).contains(&x) && (1..=5).contains(&y);
            let door = x == 8 && y == 5;
            let path = (x == 8 && (6..=8).contains(&y)) || (y == 6 && (7..=9).contains(&x));
            let material = if door {
                &palette.door_open
            } else if building {
                &palette.building
            } else if road {
                &palette.road
            } else if path {
                &palette.path
            } else {
                &palette.grass
            };
            spawn_tile(
                commands, palette, projection, SITE_W, SITE_H, x, y, material, 0.0,
            );
        }
    }
    // A canopy and the entrance marker make the doorway legible in both views.
    spawn_tile(
        commands,
        palette,
        projection,
        SITE_W,
        SITE_H,
        8,
        5,
        &palette.note,
        2.0,
    );
    let door = doorway_cell(Place::Grounds);
    spawn_actor(
        commands, palette, projection, SITE_W, SITE_H, door.x, door.y,
    );
}

fn draw_ward(commands: &mut Commands, palette: &Palette, projection: Projection, view: &View) {
    let portal = doorway_cell(Place::WardCutaway);
    for y in 0..WARD_H {
        for x in 0..WARD_W {
            let outer_wall = x == 0 || y == 0 || x == WARD_W - 1 || y == WARD_H - 1;
            let divider = x == 6 && y > 0 && y < WARD_H - 1 && y != 4;
            let outside_door = x == portal.x && y == portal.y;
            let material = if outside_door {
                &palette.door_open
            } else if outer_wall || divider {
                &palette.wall
            } else {
                &palette.floor
            };
            spawn_tile(
                commands, palette, projection, WARD_W, WARD_H, x, y, material, 0.0,
            );
        }
    }

    // Fixtures are fixed furnishings. The physical key is never drawn.
    fixture(commands, palette, projection, 2, 2);
    fixture(commands, palette, projection, 9, 2);
    fixture(commands, palette, projection, 10, 4);
    fixture(commands, palette, projection, 4, 6);
    if view.cognition.board_occupied == Some(true) {
        spawn_tile(
            commands,
            palette,
            projection,
            WARD_W,
            WARD_H,
            4,
            6,
            &palette.note,
            3.0,
        );
    }
    if !view.shared.open {
        spawn_tile(
            commands,
            palette,
            projection,
            WARD_W,
            WARD_H,
            10,
            2,
            &palette.door_closed,
            3.0,
        );
    } else {
        spawn_tile(
            commands,
            palette,
            projection,
            WARD_W,
            WARD_H,
            10,
            2,
            &palette.door_open,
            3.0,
        );
    }
    // Tray readout is public; do not infer or draw the hidden key location.
    let tray_material = if view.shared.tea || view.shared.cups {
        &palette.note
    } else {
        &palette.fixture
    };
    spawn_tile(
        commands,
        palette,
        projection,
        WARD_W,
        WARD_H,
        9,
        4,
        tray_material,
        3.0,
    );

    let (x, y) = match view.cognition.room {
        Room::Dayroom => (3, 4),
        Room::Kitchen => (9, 5),
    };
    spawn_actor(commands, palette, projection, WARD_W, WARD_H, x, y);
}

fn fixture(commands: &mut Commands, palette: &Palette, projection: Projection, x: u8, y: u8) {
    spawn_tile(
        commands,
        palette,
        projection,
        WARD_W,
        WARD_H,
        x,
        y,
        &palette.fixture,
        2.0,
    );
}

fn spawn_tile(
    commands: &mut Commands,
    palette: &Palette,
    projection: Projection,
    width: u8,
    height: u8,
    x: u8,
    y: u8,
    material: &Handle<ColorMaterial>,
    z: f32,
) {
    let (px, py) = tile_position(projection, width, height, x, y);
    let mesh = match projection {
        Projection::TopDown => palette.square.clone(),
        Projection::Isometric => palette.diamond.clone(),
    };
    commands.spawn((
        Mesh2d(mesh),
        MeshMaterial2d(material.clone()),
        Transform::from_xyz(px, py, z + f32::from(x + y) * 0.001),
        SceneEntity,
    ));
}

fn spawn_actor(
    commands: &mut Commands,
    palette: &Palette,
    projection: Projection,
    width: u8,
    height: u8,
    x: u8,
    y: u8,
) {
    let (px, py) = tile_position(projection, width, height, x, y);
    commands.spawn((
        Mesh2d(palette.circle.clone()),
        MeshMaterial2d(palette.actor.clone()),
        Transform::from_xyz(px, py, 10.0),
        SceneEntity,
    ));
}

fn update_hud(
    map: Res<MapState>,
    released: Res<ReleasedView>,
    mut text: Query<&mut Text2d, With<Hud>>,
) {
    if !map.is_changed() && !released.is_changed() {
        return;
    }
    let view = &released.0;
    let mut message = match map.place {
        Place::Grounds => format!(
            "ST GABRIEL'S · HOSPITAL GROUNDS · {:?}\nT top-down/isometric · E enter Ward 4",
            map.projection
        ),
        Place::WardCutaway => format!(
            "WARD 4 CUTAWAY · {} · {:?}\nT top-down/isometric · E return outside",
            room_name(view.cognition.room),
            map.projection
        ),
    };
    if map.place == Place::WardCutaway {
        let phase = match view.shared.phase {
            0 => "Morning",
            1 => "Afternoon",
            2 => "Night",
            _ => "Lights out",
        };
        let lock = if view.shared.open {
            "unlocked"
        } else {
            "locked"
        };
        let tray = if view.shared.tea {
            "tea served"
        } else if view.shared.cups {
            "cups laid out"
        } else {
            "empty tray"
        };
        message.push_str(&format!("\n{phase} · pantry {lock} · {tray}"));
        if let Some(place) = view.cognition.recall {
            message.push_str(&format!("\nYou remember the key {}.", spot_name(place)));
        }
        if let Some(finding) = view.cognition.last_search {
            message.push_str(&format!("\nLast search: {}", finding_name(finding)));
        }
        message.push_str("\nAvailable actions (press the matching number):");
        for (index, action) in view.actions.iter().enumerate() {
            if index < 9 {
                message.push_str(&format!("\n{} · {}", index + 1, action_name(*action)));
            }
        }
    }
    message.push_str(
        "\nOnly your current View is drawn. No current key position or other resident is shown.",
    );
    if let Ok(mut current) = text.single_mut() {
        current.0 = message;
    }
}

fn room_name(room: Room) -> &'static str {
    match room {
        Room::Dayroom => "DAYROOM",
        Room::Kitchen => "KITCHEN",
    }
}

fn spot_name(spot: Spot) -> &'static str {
    match spot {
        Spot::Tin => "behind the biscuit tin",
        Spot::Drawer => "in the cutlery drawer",
    }
}

fn finding_name(finding: Finding) -> String {
    match finding {
        Finding::Found(spot) => format!("key found {}", spot_name(spot)),
        Finding::Empty(spot) => format!("no key {}", spot_name(spot)),
    }
}

fn action_name(action: Action) -> &'static str {
    match action {
        Action::Walk => "walk",
        Action::Look(Spot::Tin) => "search tin",
        Action::Look(Spot::Drawer) => "search drawer",
        Action::Take => "take key",
        Action::Pin => "pin scrap",
        Action::Read => "read scrap",
        Action::Remove => "remove scrap",
        Action::Listen => "listen",
        Action::AskLen => "ask Len",
        Action::Unlock => "unlock pantry",
        Action::Cups => "lay out cups",
        Action::Brew => "brew tea",
        Action::Ready => "ready",
    }
}
