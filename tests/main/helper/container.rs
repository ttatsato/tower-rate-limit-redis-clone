use podi::{Container, ContainerError};
use std::convert::Infallible;

const CONF_PATH: &str = "/usr/local/etc/valkey/valkey.conf";

pub struct KvContainer {
    container_name: String,
    args: Vec<String>,
    cmd: Vec<String>,
}

impl Container for KvContainer {
    type Error = Infallible;

    fn name(&self, _: podi::Sealed) -> &str {
        &self.container_name
    }

    fn image(&self, _: podi::Sealed) -> &str {
        "valkey/valkey:9.0.0-rc1-alpine3.22"
    }

    fn args(&self, _: podi::Sealed) -> Vec<&str> {
        self.args.iter().map(String::as_str).collect()
    }

    fn cmd(&self, _: podi::Sealed) -> Vec<&str> {
        self.cmd.iter().map(String::as_str).collect()
    }
}

impl KvContainer {
    pub fn new(port: u16) -> Self {
        Self {
            container_name: format!("trlr_test_{port}"),
            args: vec![
                "--publish".to_string(),
                format!("{port}:6379"),
                "--volume".to_string(),
                format!(
                    "{}/tests/valkey.conf:{CONF_PATH}",
                    env!("CARGO_MANIFEST_DIR")
                ),
            ],
            cmd: vec!["valkey-server".to_string(), CONF_PATH.to_string()],
        }
    }

    pub fn start(&self) -> Result<(), ContainerError<Infallible>> {
        podi::start(self)
    }

    pub fn remove(&self) -> Result<(), ContainerError<Infallible>> {
        podi::stop(self, true)
    }
}
