use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use std::collections::VecDeque;
use std::f32::consts::TAU;
use std::sync::{Mutex, OnceLock};

const COLORS: [(&str, Color); 6] = [
    ("R", Color::srgb(0.94, 0.08, 0.08)),
    ("O", Color::srgb(1.0, 0.42, 0.04)),
    ("Y", Color::srgb(1.0, 0.82, 0.04)),
    ("G", Color::srgb(0.05, 0.62, 0.16)),
    ("B", Color::srgb(0.05, 0.30, 0.95)),
    ("V", Color::srgb(0.54, 0.18, 0.82)),
];

#[derive(Clone, Copy)]
struct JumpEvent {
    distance: u8,
    total_distance: i32,
    letter: char,
}

#[derive(Resource)]
struct VisualState {
    pending_jumps: VecDeque<JumpEvent>,
    tick_timer: Timer,
    active_light: usize,
}

impl Default for VisualState {
    fn default() -> Self {
        Self {
            pending_jumps: VecDeque::new(),
            tick_timer: Timer::from_seconds(0.25, TimerMode::Repeating),
            active_light: 0,
        }
    }
}

#[derive(Component)]
struct ColorOrb(usize);

#[derive(Component)]
struct DistanceDisplay;

#[derive(Component)]
struct CurrentLetterDisplay;

static JUMP_QUEUE: OnceLock<Mutex<VecDeque<JumpEvent>>> = OnceLock::new();

fn jump_queue() -> &'static Mutex<VecDeque<JumpEvent>> {
    JUMP_QUEUE.get_or_init(|| Mutex::new(VecDeque::new()))
}

pub fn emit_jump_event(distance: u8, total_distance: i32, letter: char) {
    if let Ok(mut queue) = jump_queue().lock() {
        queue.push_back(JumpEvent {
            distance,
            total_distance,
            letter,
        });
    }
}

fn drain_jump_events() -> Vec<JumpEvent> {
    if let Ok(mut queue) = jump_queue().lock() {
        queue.drain(..).collect()
    } else {
        Vec::new()
    }
}

pub fn run() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.012, 0.025, 0.075)))
        .insert_resource(VisualState::default())
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "AoC Day 02".to_string(),
                resolution: (1360_u32, 800_u32).into(),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, (setup_scene, load_initial_events))
        .add_systems(Update, (process_jump_events, pan_camera))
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
        Transform::from_xyz(0.0, 13.0, 22.0).looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y),
    ));

    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.88, 0.93, 1.0),
        brightness: 95.0,
        ..default()
    });

    commands.spawn((
        DirectionalLight {
            color: Color::srgb(0.44, 0.56, 0.82),
            illuminance: 950.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(1.0, 60.0, 1.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn((
        Mesh3d(meshes.add(Mesh::from(Cuboid::new(100.0, 0.2, 100.0)))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.12, 0.17, 0.28),
            perceptual_roughness: 0.96,
            ..default()
        })),
        Transform::from_xyz(0.0, -0.1, 0.0),
    ));

    commands.spawn((
        Text::new("0"),
        TextFont::from_font_size(30.0),
        TextColor(Color::srgb(0.88, 0.94, 1.0)),
        Node {
            position_type: PositionType::Absolute,
            top: px(18),
            right: px(24),
            ..default()
        },
        DistanceDisplay,
    ));

    commands.spawn((
        Text::new(" "),
        TextFont::from_font_size(30.0),
        TextColor(Color::srgb(0.88, 0.94, 1.0)),
        Node {
            position_type: PositionType::Absolute,
            top: px(18),
            left: px(24),
            ..default()
        },
        CurrentLetterDisplay,
    ));

    let green_materials = [
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.018, 0.13, 0.045),
            perceptual_roughness: 0.94,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.028, 0.21, 0.075),
            perceptual_roughness: 0.94,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.045, 0.29, 0.10),
            perceptual_roughness: 0.94,
            ..default()
        }),
    ];
    let greenery_mesh = meshes.add(Mesh::from(Sphere::new(0.85)));
    let sprig_mesh = meshes.add(Mesh::from(Cone::new(0.32, 1.0)));

    // Overlapping greenery and outward-facing sprigs form the wreath ring.
    for index in 0..48 {
        let angle = index as f32 * TAU / 48.0;
        let outward = Vec3::new(angle.cos(), 0.0, angle.sin());
        let center = outward * 6.0;
        let green = green_materials[index % green_materials.len()].clone();

        commands.spawn((
            Mesh3d(greenery_mesh.clone()),
            MeshMaterial3d(green.clone()),
            Transform::from_xyz(center.x, 0.75, center.z)
                .with_scale(Vec3::new(1.0, 0.65, 1.0))
                .with_rotation(Quat::from_rotation_y(angle)),
        ));

        commands.spawn((
            Mesh3d(sprig_mesh.clone()),
            MeshMaterial3d(green),
            Transform::from_translation(Vec3::new(center.x, 0.95, center.z) + outward * 0.25)
                .with_rotation(Quat::from_rotation_arc(Vec3::Y, outward)),
        ));
    }

    const LIGHT_COUNT: usize = 18;
    let orb_mesh = meshes.add(Mesh::from(Sphere::new(0.72)));
    for index in 0..LIGHT_COUNT {
        let (_, color) = COLORS[index % COLORS.len()];
        // Increasing angles travel clockwise when viewed from the camera.
        let angle = index as f32 * TAU / LIGHT_COUNT as f32 - TAU / 4.0;
        let x = angle.cos() * 5.9;
        let z = angle.sin() * 5.9;

        commands.spawn((
            Mesh3d(orb_mesh.clone()),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: color,
                emissive: color.to_linear() * 0.45,
                perceptual_roughness: 0.28,
                metallic: 0.08,
                ..default()
            })),
            PointLight {
                color,
                intensity: 35.0,
                range: 5.5,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(x, 1.85, z),
            ColorOrb(index),
        ));
    }
}

fn load_initial_events(mut state: ResMut<VisualState>) {
    state.pending_jumps.extend(drain_jump_events());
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

    let horizontal = keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight);
    let left = keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft);
    let forward_key = keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp);
    let backward = keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown);
    let direction = right * (horizontal as i8 - left as i8) as f32
        + forward * (forward_key as i8 - backward as i8) as f32;

    if direction.length_squared() > 0.0 {
        transform.translation += direction.normalize() * 14.0 * time.delta_secs();
    }
}

fn process_jump_events(
    time: Res<Time>,
    mut state: ResMut<VisualState>,
    mut orbs: Query<(
        &ColorOrb,
        &mut Transform,
        &MeshMaterial3d<StandardMaterial>,
        &mut PointLight,
    )>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut distance_display: Query<&mut Text, (With<DistanceDisplay>, Without<CurrentLetterDisplay>)>,
    mut letter_display: Query<&mut Text, (With<CurrentLetterDisplay>, Without<DistanceDisplay>)>,
) {
    state.pending_jumps.extend(drain_jump_events());

    if !state.tick_timer.tick(time.delta()).just_finished() {
        return;
    }
    let Some(event) = state.pending_jumps.pop_front() else {
        return;
    };
    state.active_light = (state.active_light + event.distance as usize) % 18;

    for (orb, mut transform, material_handle, mut point_light) in &mut orbs {
        let active = orb.0 == state.active_light;
        transform.scale = Vec3::splat(if active { 1.4 } else { 1.0 });
        point_light.intensity = if active { 1_100.0 } else { 35.0 };

        if let Some(mut material) = materials.get_mut(&material_handle.0) {
            material.emissive =
                COLORS[orb.0 % COLORS.len()].1.to_linear() * if active { 10.0 } else { 0.45 };
        }
    }

    if let Ok(mut text) = letter_display.single_mut() {
        text.0 = event.letter.to_string();
    }
    if let Ok(mut text) = distance_display.single_mut() {
        text.0 = event.total_distance.to_string();
    }
}
