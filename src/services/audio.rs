use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::{fs::File, io::BufReader};
use std::{
    path::{Path, PathBuf},
    sync::mpsc::Sender,
    thread::JoinHandle,
};

use rodio::{Decoder, DeviceSinkBuilder, Player, mixer::Mixer};
use tracing::{error, info, warn};

use crate::domain::sound::Sound;

const DEFAULT_VOLUME: f32 = 1.0;

fn effective_volume(volume: f32, muted: bool) -> f32 {
    if muted { 0.0 } else { volume }
}

fn file_name(sound: Sound) -> &'static str {
    match sound {
        Sound::Fire => "fire.mp3",
        Sound::Rain => "rain.mp3",
        Sound::Wave => "wave.mp3",
        Sound::Wind => "wind.mp3",
    }
}

enum AudioCommand {
    Play(Sound),
    Stop,
    SetMuted(bool),
    Shutdown,
}

pub struct AudioEngine {
    tx: Sender<AudioCommand>,
    thread: Option<JoinHandle<()>>,
}

impl AudioEngine {
    pub fn new(sounds_dir: PathBuf) -> Self {
        let (tx, rx) = mpsc::channel();

        let thread = thread::Builder::new()
            .name("audio".into())
            .spawn(move || run_audio_thread(rx, sounds_dir))
            .map_err(|err| error!("could not start the audio thread: {err}"))
            .ok();

        Self { tx, thread }
    }

    pub fn play(&self, sound: Sound) {
        self.send(AudioCommand::Play(sound))
    }

    pub fn stop(&self) {
        self.send(AudioCommand::Stop)
    }

    pub fn set_muted(&self, muted: bool) {
        self.send(AudioCommand::SetMuted(muted))
    }

    fn send(&self, command: AudioCommand) {
        if self.tx.send(command).is_err() {
            warn!("the audio thread is not running, command dropped");
        }
    }
}

impl Drop for AudioEngine {
    fn drop(&mut self) {
        let _ = self.tx.send(AudioCommand::Shutdown);
        if let Some(handle) = self.thread.take()
            && handle.join().is_err()
        {
            warn!("the audio thread has panicked")
        }
    }
}

fn run_audio_thread(rx: Receiver<AudioCommand>, sounds_dir: PathBuf) {
    // Keep `sink` alive for the whole thread: dropping it closes the audio device.
    let mut sink = match DeviceSinkBuilder::open_default_sink() {
        Ok(sink) => sink,
        Err(err) => {
            error!("could not open the default audio output: {err}");
            return;
        }
    };
    sink.log_on_drop(false);

    let mut player: Option<Player> = None;
    let mut muted = false;

    // `recv` blocks until a command arrives, and fails once every Sender is gone.
    while let Ok(command) = rx.recv() {
        match command {
            AudioCommand::Play(sound) => {
                drop(player.take()); // dropping the old Player stops it
                player = play_looped(sink.mixer(), &sounds_dir, sound, muted);
            }
            AudioCommand::Stop => player = None,
            AudioCommand::SetMuted(value) => {
                muted = value;
                if let Some(player) = &player {
                    player.set_volume(effective_volume(DEFAULT_VOLUME, muted));
                }
            }
            AudioCommand::Shutdown => break,
        }
    }
    info!("Audio thread exited");
}

/// Starts `sound` looping forever on a new Player connected to `mixer`.
/// Returns `None` (after logging why) if the file can't be opened or decoded.
fn play_looped(mixer: &Mixer, sounds_dir: &Path, sound: Sound, muted: bool) -> Option<Player> {
    let path = sounds_dir.join(file_name(sound));
    let file = match File::open(&path) {
        Ok(file) => file,
        Err(err) => {
            warn!("could not open {}: {err}", path.display());
            return None;
        }
    };
    let source = match Decoder::new_looped(BufReader::new(file)) {
        Ok(source) => source,
        Err(err) => {
            warn!("could not decode {}: {err}", path.display());
            return None;
        }
    };

    let player = Player::connect_new(mixer);
    player.set_volume(effective_volume(DEFAULT_VOLUME, muted));
    player.append(source);
    Some(player)
}
