use std::path::PathBuf;

use bevy::{
    asset::{AssetPath, LoadedFolder},
    prelude::*,
};
use bevy_seedling::pool::PlaybackCompletion;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(AssetPlugin {
            file_path: "teraknorn".into(),
            ..default()
        }))
        .add_plugins(SoundsPlugin)
        .run();
}

pub struct SoundsPlugin;

impl Plugin for SoundsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, init_sounds)
            .add_systems(Update, sound_demo)
            .add_plugins(bevy_seedling::SeedlingPlugin::default())
            .add_observer(sound_done)
            .add_observer(separate::process_sound_ops);
    }
}

#[derive(Debug, Resource, Reflect)]
#[reflect(Resource)]
struct MascotSounds {
    sounds: Handle<LoadedFolder>,
}

#[derive(Debug, Event)]
pub struct MascotSyncToBevy {
    pub runtime_ops: Vec<FromRuntimeOp>,
}

#[derive(Debug)]
pub enum FromRuntimeOp {
    PlaySound(STSoundSpec),
    Bogus,
}

#[derive(Copy, Clone, Debug)]
#[repr(C)]
pub struct STSoundSpec {
    pub soundData: MTSound,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Reflect)]
#[repr(transparent)]
pub struct MTSound(pub i16);

impl MTSound {
    pub const fn empty() -> Self {
        Self(0)
    }
}

impl Default for MTSound {
    fn default() -> Self {
        Self::empty()
    }
}

impl Into<AssetPath<'static>> for MTSound {
    fn into(self) -> AssetPath<'static> {
        let mut path = PathBuf::new();
        path.push("sounds");
        path.push(format!("{}.wav", self.0));
        AssetPath::from_path_buf(path)
    }
}

fn init_sounds(mut commands: Commands, assets: Res<AssetServer>) {
    let sounds = assets.load_folder("sounds");
    commands.insert_resource(MascotSounds { sounds });
}

fn sound_done(trigger: On<PlaybackCompletion>) {
    tracing::info!(?trigger, "sound done");
}

fn sound_demo(mut commands: Commands, time: Res<Time>, mut timer: Local<Option<Timer>>) {
    let timer = timer.get_or_insert_with(|| Timer::from_seconds(2.5, TimerMode::Repeating));
    timer.tick(time.delta());
    if timer.just_finished() {
        commands.trigger(MascotSyncToBevy {
            runtime_ops: vec![
                FromRuntimeOp::PlaySound(STSoundSpec {
                    soundData: MTSound(414),
                }),
                FromRuntimeOp::PlaySound(STSoundSpec {
                    soundData: MTSound(601),
                }),
            ],
        });
    }
}

mod separate {
    use bevy::{
        asset::AssetServer,
        ecs::{
            observer::On,
            system::{Commands, Res},
        },
        prelude::SpawnRelated,
    };
    use bevy_seedling::prelude::*;

    use super::{FromRuntimeOp, MascotSyncToBevy};

    pub fn process_sound_ops(
        ev_sync: On<MascotSyncToBevy>,
        mut commands: Commands,
        assets: Res<AssetServer>,
    ) {
        for op in &ev_sync.runtime_ops {
            let FromRuntimeOp::PlaySound(spec) = op else {
                continue;
            };

            tracing::info!(?spec, "PlaySound");

            commands.spawn((
                SamplePlayer::new(assets.load(spec.soundData)),
                PlaybackSettings::default().with_play_from(PlayFrom::BEGINNING),
                DefaultPool,
                sample_effects![VolumeNode::default()],
            ));
        }
    }
}
