#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sound {
    Rain,
    Wind,
    Wave,
    Fire,
}

impl Sound {
    pub const ALL: [Sound; 4] = [Sound::Rain, Sound::Fire, Sound::Wave, Sound::Wind];
}
