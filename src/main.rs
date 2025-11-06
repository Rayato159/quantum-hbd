use bevy::prelude::*;
use bevy::time::common_conditions::on_timer;
use rand::Rng;
use std::time::Duration;

const PARTICLE_COUNT: usize = 30;
const PARTICLE_SIZE: f32 = 8.0;
const COLLAPSE_SPEED: f32 = 500.0;

#[derive(States, Debug, Clone, Eq, PartialEq, Hash, Default)]
enum QuantumState {
    #[default]
    Superposition,
    Collapsing,
    Collapsed,
}

#[derive(Component)]
struct Particle {
    // Each particle has its own phase for organic motion
    phase: f32,
    frequency: f32,
    amplitude: f32,
}

#[derive(Resource)]
struct BirthdayMessage(String);

#[derive(Component)]
struct HBDText;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "HBD to Pae".to_string(),
                resolution: (640, 480).into(),
                ..default()
            }),
            ..default()
        }))
        .init_state::<QuantumState>()
        .insert_resource(BirthdayMessage("HBD, Pae!".to_string()))
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                update_particles.run_if(in_state(QuantumState::Superposition)),
                handle_collapse_trigger,
                collapse_particles.run_if(in_state(QuantumState::Collapsing)),
            ),
        )
        .add_systems(
            Update,
            show_hbd_text.run_if(on_timer(Duration::from_secs_f32(0.1))),
        )
        .run();
}

// Setup the initial scene with particles in superposition
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn(Camera2d);
    commands.insert_resource(ClearColor(Color::srgb(0.02, 0.02, 0.1)));

    let mut rng = rand::rng();

    for _ in 0..PARTICLE_COUNT {
        let x = rng.random_range(-200.0..200.0);
        let y = rng.random_range(-150.0..150.0);

        let particle_material = materials.add(ColorMaterial::from(Color::hsl(
            200.0 + rng.random_range(-30.0..30.0),
            0.8,
            0.7,
        )));

        commands.spawn((
            Particle {
                phase: rng.random_range(0.0..2.0 * std::f32::consts::PI),
                frequency: rng.random_range(0.5..2.0),
                amplitude: rng.random_range(20.0..50.0),
            },
            Mesh2d(meshes.add(Circle::new(PARTICLE_SIZE)).into()),
            MeshMaterial2d(particle_material),
            Transform::from_xyz(x, y, 0.0),
        ));
    }
}

fn update_particles(time: Res<Time>, mut particles: Query<(&mut Transform, &Particle)>) {
    for (mut transform, particle) in particles.iter_mut() {
        let t = time.elapsed_secs();

        let x_offset = particle.amplitude * (t * particle.frequency + particle.phase).sin();

        let y_offset =
            particle.amplitude * (t * particle.frequency * 0.7 + particle.phase * 1.3).cos();

        transform.translation.x = x_offset * 1.5;
        transform.translation.y = y_offset * 1.0;
        transform.rotation = Quat::from_rotation_z(t * 0.5 + particle.phase);
    }
}

fn handle_collapse_trigger(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<QuantumState>>,
    current_state: Res<State<QuantumState>>,
) {
    if keyboard_input.just_pressed(KeyCode::Space)
        && *current_state.get() == QuantumState::Superposition
    {
        next_state.set(QuantumState::Collapsing);
    }
}

fn collapse_particles(
    time: Res<Time>,
    mut particles: Query<(&mut Transform, &Particle)>,
    mut next_state: ResMut<NextState<QuantumState>>,
) {
    let mut all_collapsed = true;
    let center = Vec3::ZERO;

    for (mut transform, _particle) in particles.iter_mut() {
        let direction = (center - transform.translation).normalize_or_zero();
        let distance = transform.translation.distance(center);

        if distance > 5.0 {
            // Move particles toward center with smooth interpolation
            let movement = direction * COLLAPSE_SPEED * time.delta_secs();
            transform.translation += movement;
            all_collapsed = false;

            // Scale down particles as they approach center
            let scale = 1.0 - (distance / 500.0).min(0.8);
            transform.scale = Vec3::splat(scale);
        } else {
            // Once at center, hide the particle
            transform.scale = Vec3::ZERO;
        }
    }

    if all_collapsed {
        next_state.set(QuantumState::Collapsed);
    }
}

fn show_hbd_text(
    mut commands: Commands,
    state: Res<State<QuantumState>>,
    message: Res<BirthdayMessage>,
    existing_texts: Query<Entity, With<HBDText>>,
) {
    if *state.get() == QuantumState::Collapsed && existing_texts.is_empty() {
        let mut rng = rand::rng();

        commands.spawn((
            Text2d(message.0.clone()),
            TextLayout::new_with_justify(Justify::Center),
            Transform::from_xyz(0.0, 0.0, 1.0),
            TextFont {
                font_size: 36.0,
                ..default()
            },
            TextColor(Color::hsl(200.0 + rng.random_range(-30.0..30.0), 0.8, 0.7)),
            HBDText,
        ));
    }
}
