use std::path::PathBuf;
use crate::c2::c2_manager::{ExfilPayload , ChannelError , Channel};

pub struct Fallback {
    pub path: PathBuf,
}

impl Fallback {
    pub fn new(path: PathBuf) -> Self {
        Fallback { path }
    }

    fn save_file(&self, _p: &ExfilPayload) -> Result<(), ChannelError> {
        todo!()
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