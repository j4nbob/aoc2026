use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use std::collections::VecDeque;
use std::sync::{Mutex, OnceLock};

const CELL_SIZE: f32 = 0.55;

enum VisualEvent {
    Map {
        trees: Vec<(usize, usize)>,
        width: usize,
        height: usize,
    },
    Square([(usize, usize); 4]),
}

#[derive(Resource, Default)]
struct VisualState {
    pending_events: VecDeque<VisualEvent>,
    tick_timer: Timer,
    square_count: usize,
    width: usize,
    height: usize,
}

#[derive(Component)]
struct SquareCounter;

static EVENT_QUEUE: OnceLock<Mutex<VecDeque<VisualEvent>>> = OnceLock::new();

fn event_queue() -> &'static Mutex<VecDeque<VisualEvent>> {
    EVENT_QUEUE.get_or_init(|| Mutex::new(VecDeque::new()))
}

pub fn emit_map(trees: Vec<(usize, usize)>, width: usize, height: usize) {
    if let Ok(mut queue) = event_queue().lock() {
        queue.push_back(VisualEvent::Map {
            trees,
            width,
            height,
        });
    }
}

pub fn emit_square(corners: [(usize, usize); 4]) {
    if let Ok(mut queue) = event_queue().lock() {
        queue.push_back(VisualEvent::Square(corners));
    }
}

fn drain_events() -> Vec<VisualEvent> {
    if let Ok(mut queue) = event_queue().lock() {
        queue.drain(..).collect()
    } else {
        Vec::new()
    }
}

pub fn run() {
    let mut state = VisualState::default();
    state.tick_timer = Timer::from_seconds(0.12, TimerMode::Repeating);

    App::new()
        .insert_resource(ClearColor(Color::srgb(0.55, 0.78, 0.98)))
        .insert_resource(state)
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "AoC Day 03".to_string(),
                resolution: (1360_u32, 800_u32).into(),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, (setup_scene, load_initial_events))
        .add_systems(Update, (process_visual_events, pan_camera))
        .run();
}

fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Camera3d::default(),
        Tonemapping::TonyMcMapface,
        Bloom::NATURAL,
        Transform::from_xyz(0.0, 48.0, 58.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.92, 0.96, 1.0),
        brightness: 260.0,
        ..default()
    });

    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.96, 0.86),
            illuminance: 8000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(1.0, 60.0, 1.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn((
        Text::new("0"),
        TextFont::from_font_size(30.0),
        TextColor(Color::srgb(0.08, 0.16, 0.24)),
        Node {
            position_type: PositionType::Absolute,
            top: px(18),
            right: px(24),
            ..default()
        },
        SquareCounter,
    ));

    commands.spawn((
        Mesh3d(meshes.add(Mesh::from(Cuboid::new(500.0, 0.2, 500.0)))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.86, 0.92, 0.98),
            perceptual_roughness: 0.96,
            ..default()
        })),
        Transform::from_xyz(0.0, -0.12, 0.0),
    ));
}

fn load_initial_events(mut state: ResMut<VisualState>) {
    state.pending_events.extend(drain_events());
}

fn process_visual_events(
    mut commands: Commands,
    time: Res<Time>,
    mut state: ResMut<VisualState>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut camera: Query<&mut Transform, With<Camera3d>>,
    mut counter: Query<&mut Text, With<SquareCounter>>,
) {
    state.pending_events.extend(drain_events());
    if !state.tick_timer.tick(time.delta()).just_finished() {
        return;
    }
    let Some(event) = state.pending_events.pop_front() else {
        return;
    };

    match event {
        VisualEvent::Map {
            trees,
            width,
            height,
        } => {
            state.width = width;
            state.height = height;
            spawn_map(
                &mut commands,
                &mut meshes,
                &mut materials,
                &trees,
                width,
                height,
            );

            let extent = width.max(height) as f32 * CELL_SIZE * 0.8 + 10.0;
            if let Ok(mut transform) = camera.single_mut() {
                *transform = Transform::from_translation(Vec3::new(0.0, extent, extent))
                    .looking_at(Vec3::ZERO, Vec3::Y);
            }
        }
        VisualEvent::Square(corners) => {
            state.square_count += 1;
            spawn_square_highlight(
                &mut commands,
                &mut meshes,
                &mut materials,
                corners,
                state.width,
                state.height,
            );
            if let Ok(mut text) = counter.single_mut() {
                text.0 = state.square_count.to_string();
            }
        }
    }
}

fn map_center(width: usize, height: usize) -> Vec3 {
    Vec3::new(
        width.saturating_sub(1) as f32 * CELL_SIZE * 0.5,
        0.0,
        height.saturating_sub(1) as f32 * CELL_SIZE * 0.5,
    )
}

fn grid_position(col: usize, row: usize, width: usize, height: usize, y: f32) -> Vec3 {
    let center = map_center(width, height);
    Vec3::new(
        col as f32 * CELL_SIZE - center.x,
        y,
        row as f32 * CELL_SIZE - center.z,
    )
}

fn spawn_map(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    trees: &[(usize, usize)],
    width: usize,
    height: usize,
) {
    let cone_meshes = [0.23, 0.17, 0.11]
        .into_iter()
        .zip([0.46, 0.38, 0.32])
        .map(|(radius, height)| meshes.add(Mesh::from(Cone::new(radius, height))))
        .collect::<Vec<_>>();
    let foliage_materials = [
        Color::srgb(0.035, 0.28, 0.065),
        Color::srgb(0.045, 0.38, 0.085),
        Color::srgb(0.06, 0.48, 0.11),
    ]
    .into_iter()
    .map(|color| {
        materials.add(StandardMaterial {
            base_color: color,
            perceptual_roughness: 0.9,
            ..default()
        })
    })
    .collect::<Vec<_>>();

    for &(col, row) in trees {
        let base = grid_position(col, row, width, height, 0.0);
        for ((mesh, material), y) in cone_meshes
            .iter()
            .zip(&foliage_materials)
            .zip([0.30, 0.57, 0.79])
        {
            commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(base + Vec3::Y * y),
            ));
        }
    }
}

fn spawn_square_highlight(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    corners: [(usize, usize); 4],
    width: usize,
    height: usize,
) {
    let min_col = corners.iter().map(|point| point.0).min().unwrap_or(0);
    let max_col = corners.iter().map(|point| point.0).max().unwrap_or(0);
    let min_row = corners.iter().map(|point| point.1).min().unwrap_or(0);
    let max_row = corners.iter().map(|point| point.1).max().unwrap_or(0);
    let side_x = (max_col - min_col) as f32 * CELL_SIZE;
    let side_z = (max_row - min_row) as f32 * CELL_SIZE;
    let material = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.72, 0.12),
        emissive: Color::srgb(1.0, 0.45, 0.035).into(),
        ..default()
    });

    let x_mid = (min_col + max_col) as f32 * 0.5 * CELL_SIZE;
    let z_mid = (min_row + max_row) as f32 * 0.5 * CELL_SIZE;
    let center = map_center(width, height);
    let y = 0.24;
    let thickness = 0.10;
    let x_length = side_x + CELL_SIZE;
    let z_length = side_z + CELL_SIZE;

    for row in [min_row, max_row] {
        let position = grid_position(min_col, row, width, height, y);
        commands.spawn((
            Mesh3d(meshes.add(Mesh::from(Cuboid::new(x_length, thickness, thickness)))),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(x_mid - center.x, y, position.z),
        ));
    }
    for col in [min_col, max_col] {
        let position = grid_position(col, min_row, width, height, y);
        commands.spawn((
            Mesh3d(meshes.add(Mesh::from(Cuboid::new(thickness, thickness, z_length)))),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(position.x, y, z_mid - center.z),
        ));
    }
}

fn pan_camera(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut camera: Query<&mut Transform, With<Camera3d>>,
) {
    let Ok(mut transform) = camera.single_mut() else {
        return;
    };
    let look = transform.forward().as_vec3();
    let forward = Vec3::new(look.x, 0.0, look.z).normalize_or_zero();
    let right = forward.cross(Vec3::Y);
    let direction = right
        * ((keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight)) as i8
            - (keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft)) as i8)
            as f32
        + forward
            * ((keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp)) as i8
                - (keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown)) as i8)
                as f32;
    if direction.length_squared() > 0.0 {
        transform.translation += direction.normalize() * 14.0 * time.delta_secs();
    }
}
