use crate::util::{self, Day01VisualEvent};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::light::NotShadowCaster;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use std::collections::{HashMap, VecDeque};
use std::f32::consts::PI;

#[derive(Resource)]
struct VisualState {
    pending_events: VecDeque<Day01VisualEvent>,
    trees: HashMap<i32, TreeVisual>,
    tick_timer: Timer,
    event_count: usize,
}

impl Default for VisualState {
    fn default() -> Self {
        Self {
            pending_events: VecDeque::new(),
            trees: HashMap::new(),
            tick_timer: Timer::from_seconds(0.12, TimerMode::Repeating),
            event_count: 0,
        }
    }
}

struct TreeVisual {
    bulbs: Vec<Entity>,
    lit_count: usize,
    foliage: Vec<Entity>,
}

#[derive(Component)]
struct Snowflake {
    base_x: f32,
    fall_speed: f32,
    sway: f32,
    phase: f32,
}

pub fn run() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.48, 0.72, 0.96)))
        .insert_resource(VisualState::default())
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "AoC Day 01".to_string(),
                resolution: (1360_u32, 800_u32).into(),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, (setup_scene, spawn_snowfall, load_initial_events))
        .add_systems(
            Update,
            (process_visual_events, animate_snowfall, pan_camera),
        )
        .run();
}

fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Text::new("0"),
        TextFont::from_font_size(30.0),
        TextColor(Color::srgb(0.06, 0.18, 0.30)),
        Node {
            position_type: PositionType::Absolute,
            top: px(18),
            left: px(0),
            right: px(0),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        },
        EventCounter,
    ));

    commands.spawn((
        Camera3d::default(),
        Tonemapping::TonyMcMapface,
        Bloom::NATURAL,
        Transform::from_xyz(0.0, 18.0, 35.0).looking_at(Vec3::new(0.0, 4.0, 0.0), Vec3::Y),
    ));

    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.88, 0.93, 1.0),
        brightness: 280.0,
        ..default()
    });

    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.93, 0.80),
            illuminance: 8000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(1.0, 60.0, 1.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // A warm winter sun sits high in the sky.
    commands.spawn((
        Mesh3d(meshes.add(Mesh::from(Sphere::new(2.4)))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.94, 0.70),
            emissive: Color::srgb(1.0, 0.78, 0.36).into(),
            ..default()
        })),
        NotShadowCaster,
        Transform::from_xyz(-8.0, 34.0, -30.0),
    ));

    commands.spawn((
        Mesh3d(meshes.add(Mesh::from(Cuboid::new(100.0, 0.2, 100.0)))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.92, 0.96, 1.0),
            perceptual_roughness: 0.96,
            metallic: 0.02,
            ..default()
        })),
        Transform::from_xyz(0.0, -0.1, 0.0),
    ));
}

fn load_initial_events(mut state: ResMut<VisualState>) {
    state.pending_events.extend(util::drain_day01_events());
}

fn spawn_snowfall(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let flake_mesh = meshes.add(Mesh::from(Sphere::new(0.045)));
    let flake_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.88, 0.94, 1.0),
        emissive: Color::srgb(0.08, 0.11, 0.20).into(),
        ..default()
    });

    let flake_count = 300;
    for i in 0..flake_count {
        let fi = i as f32;
        let x = (fi * 13.37).sin() * 28.0;
        let z = (fi * 7.91).cos() * 24.0;
        let start_y = 1.0 + (fi * 9.7).sin().abs() * 24.0;

        commands.spawn((
            Mesh3d(flake_mesh.clone()),
            MeshMaterial3d(flake_material.clone()),
            Transform::from_xyz(x, start_y, z),
            Snowflake {
                base_x: x,
                fall_speed: 0.8 + (fi * 1.31).sin().abs() * 1.1,
                sway: 0.3 + (fi * 0.73).cos().abs() * 0.7,
                phase: fi * 0.37,
            },
        ));
    }
}

fn animate_snowfall(time: Res<Time>, mut flakes: Query<(&mut Transform, &mut Snowflake)>) {
    let t = time.elapsed_secs();
    let dt = time.delta_secs();

    for (mut transform, flake) in &mut flakes {
        transform.translation.y -= flake.fall_speed * dt;

        if transform.translation.y < 0.1 {
            transform.translation.y = 25.0;
        }

        transform.translation.x = flake.base_x + (t + flake.phase).sin() * flake.sway;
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

fn process_visual_events(
    mut commands: Commands,
    time: Res<Time>,
    mut state: ResMut<VisualState>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut bulb_materials: Query<&mut MeshMaterial3d<StandardMaterial>>,
    mut counter: Query<&mut Text, With<EventCounter>>,
) {
    state.pending_events.extend(util::drain_day01_events());

    if !state.tick_timer.tick(time.delta()).just_finished() {
        return;
    }

    let Some(event) = state.pending_events.pop_front() else {
        return;
    };
    state.event_count += 1;
    if let Ok(mut text) = counter.single_mut() {
        text.0 = state.event_count.to_string();
    }

    match event {
        Day01VisualEvent::NumberCounted { value, count } => {
            if let Some(tree) = state.trees.get_mut(&value) {
                light_tree_to_count(tree, count, &mut bulb_materials, &mut materials);
            } else {
                let index = state.trees.len();
                let tree = spawn_tree_for_key(
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                    value,
                    count,
                    index,
                );
                state.trees.insert(value, tree);
            }
        }
        Day01VisualEvent::HighlightTrees { values } => {
            let gold = materials.add(StandardMaterial {
                base_color: Color::srgb(1.0, 0.62, 0.08),
                emissive: Color::srgb(0.28, 0.12, 0.01).into(),
                perceptual_roughness: 0.85,
                ..default()
            });
            for value in values {
                if let Some(tree) = state.trees.get(&value) {
                    for entity in &tree.foliage {
                        if let Ok(mut material) = bulb_materials.get_mut(*entity) {
                            material.0 = gold.clone();
                        }
                    }
                }
            }
        }
        Day01VisualEvent::LowlightTrees { values } => {
            let brown = materials.add(StandardMaterial {
                base_color: Color::srgb(0.38, 0.16, 0.055),
                emissive: Color::srgb(0.045, 0.012, 0.002).into(),
                perceptual_roughness: 0.92,
                ..default()
            });
            for value in values {
                if let Some(tree) = state.trees.get(&value) {
                    for entity in &tree.foliage {
                        if let Ok(mut material) = bulb_materials.get_mut(*entity) {
                            material.0 = brown.clone();
                        }
                    }
                }
            }
        }
    }
}

fn spawn_tree_for_key(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    key: i32,
    count: i32,
    index: usize,
) -> TreeVisual {
    let row = index / 5;
    let col = index % 5;
    let offset = [0.0, -1.0, 1.0, -2.0, 2.0][col];
    let x = offset * 7.0;
    let z = row as f32 * 8.5 - 8.0;

    let trunk_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.30, 0.18, 0.10),
        perceptual_roughness: 0.92,
        ..default()
    });
    let foliage_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.04, 0.34, 0.10),
        perceptual_roughness: 0.95,
        ..default()
    });
    let mut foliage = Vec::with_capacity(4);

    commands.spawn((
        Mesh3d(meshes.add(Mesh::from(Cylinder::new(0.32, 2.5)))),
        MeshMaterial3d(trunk_material),
        Transform::from_xyz(x, 1.25, z),
    ));

    foliage.push(
        commands
            .spawn((
                Mesh3d(meshes.add(Mesh::from(Cone::new(2.25, 3.2)))),
                MeshMaterial3d(foliage_material.clone()),
                Transform::from_xyz(x, 2.4, z),
            ))
            .id(),
    );

    foliage.push(
        commands
            .spawn((
                Mesh3d(meshes.add(Mesh::from(Cone::new(1.8, 2.7)))),
                MeshMaterial3d(foliage_material.clone()),
                Transform::from_xyz(x, 3.7, z),
            ))
            .id(),
    );

    foliage.push(
        commands
            .spawn((
                Mesh3d(meshes.add(Mesh::from(Cone::new(1.3, 2.2)))),
                MeshMaterial3d(foliage_material.clone()),
                Transform::from_xyz(x, 4.8, z),
            ))
            .id(),
    );

    foliage.push(
        commands
            .spawn((
                Mesh3d(meshes.add(Mesh::from(Cone::new(0.85, 1.8)))),
                MeshMaterial3d(foliage_material.clone()),
                Transform::from_xyz(x, 5.65, z),
            ))
            .id(),
    );

    // Gold bars outline a five-point star and leave its center open.
    let star_material = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.70, 0.12),
        emissive: Color::srgb(0.8, 0.35, 0.03).into(),
        ..default()
    });
    let star_mesh = meshes.add(Mesh::from(Cuboid::new(1.0, 0.11, 0.10)));
    let points: Vec<Vec2> = (0..10)
        .map(|point| {
            let angle = PI / 2.0 - point as f32 * PI / 5.0;
            let radius = if point % 2 == 0 { 0.78 } else { 0.36 };
            Vec2::new(angle.cos() * radius, angle.sin() * radius)
        })
        .collect();

    for point in 0..points.len() {
        let start = points[point];
        let end = points[(point + 1) % points.len()];
        let segment = end - start;
        let midpoint = (start + end) * 0.5;
        commands.spawn((
            Mesh3d(star_mesh.clone()),
            MeshMaterial3d(star_material.clone()),
            Transform::from_xyz(x + midpoint.x, 6.65 + midpoint.y, z)
                .with_rotation(Quat::from_rotation_z(segment.y.atan2(segment.x)))
                .with_scale(Vec3::new(segment.length(), 1.0, 1.0)),
        ));
    }

    spawn_value_mesh(
        commands,
        meshes,
        star_material,
        key,
        Vec3::new(x, 6.65, z + 0.20),
    );

    let bulb_total = 32;
    let lit_count = count.clamp(0, bulb_total as i32) as usize;
    let mut bulbs = Vec::with_capacity(bulb_total);

    for bulb_index in 0..bulb_total {
        let angle = bulb_index as f32 * 0.63 + (key as f32 * 0.3);
        let ring_radius = 1.2 - (bulb_index as f32 * 0.018).min(0.7);
        let ring_height = 2.5 + (bulb_index % 6) as f32 * 0.52;
        let bulb_x = x + ring_radius * angle.cos();
        let bulb_z = z + ring_radius * angle.sin();
        let bulb_y = ring_height.min(5.8);
        let color = if bulb_index < lit_count {
            bulb_color_for_index(bulb_index)
        } else {
            Color::srgb(0.06, 0.06, 0.06)
        };
        let emissive = if bulb_index < lit_count {
            color.to_linear() * 4.0
        } else {
            Color::BLACK.to_linear()
        };

        let bulb_entity = commands
            .spawn((
                Mesh3d(meshes.add(Mesh::from(Sphere::new(0.15)))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: color,
                    emissive,
                    perceptual_roughness: 0.35,
                    metallic: 0.15,
                    ..default()
                })),
                Transform::from_xyz(bulb_x, bulb_y, bulb_z),
            ))
            .id();
        bulbs.push(bulb_entity);
    }

    TreeVisual {
        bulbs,
        lit_count,
        foliage,
    }
}

fn spawn_value_mesh(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    material: Handle<StandardMaterial>,
    value: i32,
    center: Vec3,
) {
    let characters: Vec<char> = value.to_string().chars().collect();
    let advance = 0.27;
    let start_x = center.x - (characters.len().saturating_sub(1) as f32 * advance) / 2.0;
    let horizontal_mesh = meshes.add(Mesh::from(Cuboid::new(0.20, 0.055, 0.08)));
    let vertical_mesh = meshes.add(Mesh::from(Cuboid::new(0.055, 0.16, 0.08)));

    for (index, character) in characters.into_iter().enumerate() {
        let x = start_x + index as f32 * advance;
        let segments = digit_segments(character);
        let placements = [
            (0, Vec2::new(0.0, 0.20)),
            (1, Vec2::new(0.09, 0.10)),
            (2, Vec2::new(0.09, -0.10)),
            (3, Vec2::new(0.0, -0.20)),
            (4, Vec2::new(-0.09, -0.10)),
            (5, Vec2::new(-0.09, 0.10)),
            (6, Vec2::ZERO),
        ];

        for (segment, offset) in placements {
            if !segments[segment] {
                continue;
            }

            let mesh = if matches!(segment, 0 | 3 | 6) {
                horizontal_mesh.clone()
            } else {
                vertical_mesh.clone()
            };
            commands.spawn((
                Mesh3d(mesh),
                MeshMaterial3d(material.clone()),
                Transform::from_xyz(x + offset.x, center.y + offset.y, center.z),
            ));
        }
    }
}

fn digit_segments(character: char) -> [bool; 7] {
    match character {
        '0' => [true, true, true, true, true, true, false],
        '1' => [false, true, true, false, false, false, false],
        '2' => [true, true, false, true, true, false, true],
        '3' => [true, true, true, true, false, false, true],
        '4' => [false, true, true, false, false, true, true],
        '5' => [true, false, true, true, false, true, true],
        '6' => [true, false, true, true, true, true, true],
        '7' => [true, true, true, false, false, false, false],
        '8' => [true, true, true, true, true, true, true],
        '9' => [true, true, true, true, false, true, true],
        '-' => [false, false, false, false, false, false, true],
        _ => [false; 7],
    }
}

fn light_tree_to_count(
    tree: &mut TreeVisual,
    target_count: i32,
    bulb_materials: &mut Query<&mut MeshMaterial3d<StandardMaterial>>,
    materials: &mut Assets<StandardMaterial>,
) {
    let target = (target_count.max(0) as usize).min(tree.bulbs.len());

    while tree.lit_count < target {
        let bulb_index = tree.lit_count;
        if let Some(entity) = tree.bulbs.get(bulb_index).copied() {
            if let Ok(mut material_ref) = bulb_materials.get_mut(entity) {
                let color = bulb_color_for_index(bulb_index);
                material_ref.0 = materials.add(StandardMaterial {
                    base_color: color,
                    emissive: color.to_linear() * 4.0,
                    ..default()
                });
            }
        }
        tree.lit_count += 1;
    }
}

fn bulb_color_for_index(index: usize) -> Color {
    // Classic Christmas palette with a touch of warm gold.
    let palette = [
        Color::srgb(0.95, 0.08, 0.10),
        Color::srgb(0.08, 0.78, 0.20),
        Color::srgb(1.0, 0.68, 0.08),
        Color::srgb(0.95, 0.08, 0.10),
        Color::srgb(0.08, 0.78, 0.20),
    ];
    palette[index % palette.len()]
}

#[derive(Component)]
struct EventCounter;
