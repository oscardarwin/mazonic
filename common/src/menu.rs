use std::time::Duration;

use bevy::prelude::*;
use bevy_rustysynth::{MidiAudio, MidiNote};

use crate::{
    game_save::WorkingLevelIndex,
    game_state::GameState,
    sound::{get_playback_settings, Note},
};
use itertools::Itertools;

pub fn setup(
    asset_server: Res<AssetServer>,
    mut commands: Commands,
    mut next_game_state: ResMut<NextState<GameState>>,
    working_level_index_query: Query<&WorkingLevelIndex>,
) {
    let notes = vec![
        Note::crotchet(60),
        Note::crotchet(62),
        Note::crotchet(64),
        Note::crotchet(67),
        Note::crotchet(69),
    ];
    let seconds_per_note = 1.0;
    let mut midi_notes = notes
        .iter()
        .map(|note| MidiNote {
            key: note.key,
            velocity: note.velocity,
            duration: Duration::from_secs_f32(note.value.as_f32() * seconds_per_note),
            ..Default::default()
        })
        .collect_vec();

    let pause_note = MidiNote {
        velocity: 0,
        duration: Duration::from_millis(800),
        ..Default::default()
    };
    midi_notes.insert(0, pause_note);
    let midi_audio = MidiAudio::Sequence(midi_notes);
    let audio_handle = asset_server.add::<MidiAudio>(midi_audio);
    commands.spawn(AudioSourceBundle {
        source: AudioPlayer(audio_handle),
        ..Default::default()
    });

    let WorkingLevelIndex(index) = working_level_index_query.single();
    if *index > 0 {
        next_game_state.set(GameState::Selector)
    } else {
        next_game_state.set(GameState::Puzzle)
    }
}
