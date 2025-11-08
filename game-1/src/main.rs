use bevy::prelude::*;
use std::f32::consts::PI; //π

pub struct WorldPlugin;
impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_camera);
        app.add_systems(Startup, spawn_attack_bar);
        app.add_systems(Startup, spawn_enemy);
        app.add_systems(Startup, start_hp);
        app.add_systems(Update, move_bar);
        app.add_systems(Update, click_checker);
        app.add_systems(Update, update_hp);
    }
}

#[derive(Resource, Default)]
struct Combo(u32);

#[derive(Component)]
struct ShowCombo;

#[derive(Component)]
struct IsCombo(bool);

#[derive(Component)]
struct Enemy;

#[derive(Resource, Default)]
struct HP(f32);

#[derive(Component)]
struct ShowHP;

#[derive(Component)]
struct PointBox;

#[derive(Component)]
struct MovingBar;

#[derive(Component)]
struct BarTimer(Timer);

#[derive(Component)]
struct BarAttackDamage(f32);

#[derive(Component)]
struct IsStopBar(bool);



fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(WorldPlugin)
        .init_resource::<HP>()
        .init_resource::<Combo>()
        .run();
}




fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn spawn_attack_bar(mut commands: Commands) {
    //Background of bar
    commands.spawn((
        Sprite {
            color: Color::srgb(0.25, 0.25, 0.25),
            custom_size: Some(Vec2::new(510.0, 60.0)),
            ..default()
        },
        Transform::from_xyz(0.0, -150.0, -1.0),
    ));
    //Bad damage
    commands.spawn((
        Sprite {
            color: Color::srgb(0.9, 0.6, 0.4),
            custom_size: Some(Vec2::new(500.0, 50.0)),
            ..default()
        },
        Transform::from_xyz(0.0, -150.0, 0.0),
        PointBox,
        BarAttackDamage(5.0),
    ));
    //Second damage
    commands.spawn((
        Sprite {
            color: Color::srgb(0.6, 0.5, 0.9),
            custom_size: Some(Vec2::new(300.0, 50.0)),
            ..default()
        },
        Transform::from_xyz(0.0, -150.0, 1.0),
        PointBox,
        BarAttackDamage(10.0),
    ));
    //Top damage
    commands.spawn((
        Sprite {
            color: Color::srgb(0.9, 0.0, 0.0),
            custom_size: Some(Vec2::new(100.0, 50.0)),
            ..default()
        },
        Transform::from_xyz(0.0, -150.0, 2.0),
        PointBox,
        BarAttackDamage(20.0),
    ));

    commands.spawn((
        Sprite {
            color: Color::srgb(0.8, 0.2, 0.0),
            custom_size: Some(Vec2::new(10.0, 50.0)),
            ..default()
        },
        Transform::from_xyz(0.0, -150.0, 3.0),
        PointBox,
        BarAttackDamage(50.0),
    ));

    //Moved Bar
    commands.spawn((
        Sprite {
            color: Color::srgb(0.0, 0.0, 0.0),
            custom_size: Some(Vec2::new(10.0, 55.0)),
            ..default()
        },
        Transform::from_xyz(-250.0, -150.0, 4.0),
        MovingBar,
        BarTimer(Timer::from_seconds(2.0, bevy::time::TimerMode::Repeating)),
        IsStopBar(false),
    ));
}

fn move_bar(
    time: Res<Time>,
    mut query: Query<(&mut Transform, &mut BarTimer, &mut IsStopBar), With<MovingBar>>,
) {
    for (mut transform, mut bar_timer, is_stop) in query.iter_mut() {
        if !is_stop.0 {
            bar_timer.0.tick(time.delta());
            if transform.translation.x <= -450.0 {
                bar_timer.0.reset();
            }
            transform.translation.x = 245.0_f32 * (PI * bar_timer.0.elapsed_secs()).sin();
        }
    }
}

fn click_checker(
    mouse: Res<ButtonInput<MouseButton>>,
    mut query: Query<&mut IsStopBar, With<MovingBar>>,
    bars: Query<&Transform, With<MovingBar>>,
    point_box: Query<(&Sprite, &Transform, &BarAttackDamage), With<PointBox>>,
    mut hp: ResMut<HP>,
) {
    for mut is_stop in query {
        if mouse.just_pressed(MouseButton::Left) {
            is_stop.0 = true;

            let bar_x: Vec<f32> = bars.iter().map(|tf| tf.translation.x).collect();
            let mut boxes: Vec<(f32, f32, f32, f32)> = point_box
                .iter()
                .map(|(sp, tf, dmg)| {
                    let harf_size = sp.custom_size.unwrap_or(Vec2::new(0.0, 0.0)).x * 0.5;
                    (harf_size, tf.translation.x, tf.translation.z, dmg.0)
                })
                .collect();

            boxes.sort_by(|a, b| b.2.total_cmp(&a.2));

            if bar_x.len() == 1 {
                for (harf_size, pos_x, _pos_z, dmg) in boxes {
                    let min_x = pos_x - harf_size;
                    let max_x = pos_x + harf_size;
                    if bar_x[0] >= min_x && bar_x[0] <= max_x {
                        hp.0 -= dmg;
                        break;
                    }
                }
            } else {
                panic!();
            }
            std::thread::sleep(std::time::Duration::new(1, 0));
            
            is_stop.0 = false;
        }
    }
}

fn spawn_enemy(mut commands: Commands, mut start_hp: ResMut<HP>) {
    commands.spawn((
        Sprite {
            color: Color::srgb(0.0, 0.8, 0.2),
            custom_size: Some(Vec2::new(40.0, 40.0)),
            ..default()
        },
        Transform::from_xyz(0.0, 100.0, 0.0),
        Enemy,
    ));
    start_hp.0 = 100.0;
}

fn start_hp(mut hp: ResMut<HP>, mut commands: Commands, asset_server: Res<AssetServer>) {
    hp.0 = 100000.0;
    commands
        .spawn((
            Text::new("HP: "),
            TextFont {
                font: asset_server.load("fonts/BebasNeue-Regular.ttf"),
                font_size: 60.0,
                ..Default::default()
            },
            TextShadow::default(),
            TextLayout::new_with_justify(Justify::Center),
            Node {
                position_type: PositionType::Absolute,
                top: px(10),
                left: px(10),
                ..Default::default()
            },
        ))
        .with_child((
            TextSpan::default(),
            TextFont {
                font: asset_server.load("fonts/BebasNeue-Regular.ttf"),
                font_size: 65.0,
                ..Default::default()
            },
            ShowHP,
        ));
}

fn update_hp(
    hp: Res<HP>, 
    mut query: Query<&mut TextSpan, With<ShowHP>>,
) {
    for mut text in query {
        let hp = hp.0;
        **text = format!("{hp}");
    }
}

fn show_combo(
    combo: Res<Combo>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    let font = asset_server.load("fonts/BebasNeue-Regular.ttf");
    let text_font = TextFont {
        font: font.clone(),
        font_size: 30.0,
        ..Default::default()
    };
    let text_justfication = Justify::Center;

    commands.spawn ((
        Text::new("COMBO: "),
        text_font.clone(),
        TextLayout::new_with_justify(text_justfication),
        ShowCombo,
    ));
}
