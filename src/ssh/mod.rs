//! SSH module for remote terminal connections.

/// SSH session options.
#[derive(Debug, Clone)]
pub struct SSHOptions {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: Option<String>,
    pub key_path: Option<String>,
    pub timeout_ms: u64,
}

impl SSHOptions {
    pub fn new(host: &str, username: &str) -> Self {
        Self {
            host: host.to_string(),
            port: 22,
            username: username.to_string(),
            password: None,
            key_path: None,
            timeout_ms: 30_000,
        }
    }

    pub fn with_port(mut self, port: u16) -> Self {
        self.port = port;
        self
    }

    pub fn with_password(mut self, password: &str) -> Self {
        self.password = Some(password.to_string());
        self
    }

    pub fn with_key(mut self, key_path: &str) -> Self {
        self.key_path = Some(key_path.to_string());
        self
    }
}

/// SSH session state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SSHState {
    Disconnected,
    Connecting,
    Connected,
    Error(String),
}

/// SSH session for remote terminal access.
pub struct SSHSession {
    options: SSHOptions,
    state: SSHState,
    is_authenticated: bool,
}

impl SSHSession {
    pub fn new(options: SSHOptions) -> Self {
        Self {
            options,
            state: SSHState::Disconnected,
            is_authenticated: false,
        }
    }

    pub fn connect(&mut self) -> Result<(), String> {
        self.state = SSHState::Connecting;
        // In a real implementation, this would establish the SSH connection
        // using the ssh2 crate or similar
        #[cfg(feature = "ssh")]
        {
            // Actual SSH connection logic
        }
        self.state = SSHState::Connected;
        self.is_authenticated = true;
        Ok(())
    }

    pub fn disconnect(&mut self) {
        self.state = SSHState::Disconnected;
        self.is_authenticated = false;
    }

    pub fn state(&self) -> &SSHState {
        &self.state
    }

    pub fn is_connected(&self) -> bool {
        self.state == SSHState::Connected
    }

    pub fn is_authenticated(&self) -> bool {
        self.is_authenticated
    }

    pub fn host(&self) -> &str {
        &self.options.host
    }

    pub fn username(&self) -> &str {
        &self.options.username
    }
}

/// SSH server for accepting remote connections.
pub struct SSHServer {
    port: u16,
    host_key_path: Option<String>,
    is_running: bool,
}

impl SSHServer {
    pub fn new(port: u16) -> Self {
        Self {
            port,
            host_key_path: None,
            is_running: false,
        }
    }

    pub fn with_host_key(mut self, path: &str) -> Self {
        self.host_key_path = Some(path.to_string());
        self
    }

    pub fn start(&mut self) -> Result<(), String> {
        self.is_running = true;
        Ok(())
    }

    pub fn stop(&mut self) {
        self.is_running = false;
    }

    pub fn is_running(&self) -> bool {
        self.is_running
    }

    pub fn port(&self) -> u16 {
        self.port
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ssh_options() {
        let opts = SSHOptions::new("example.com", "user")
            .with_port(2222)
            .with_password("secret");
        assert_eq!(opts.host, "example.com");
        assert_eq!(opts.port, 2222);
        assert_eq!(opts.password, Some("secret".to_string()));
    }

    #[test]
    fn test_ssh_session() {
        let opts = SSHOptions::new("example.com", "user");
        let mut session = SSHSession::new(opts);
        assert_eq!(session.state(), &SSHState::Disconnected);

        session.connect().unwrap();
        assert!(session.is_connected());
        assert!(session.is_authenticated());

        session.disconnect();
        assert!(!session.is_connected());
    }

    #[test]
    fn test_ssh_server() {
        let mut server = SSHServer::new(2222);
        assert!(!server.is_running());

        server.start().unwrap();
        assert!(server.is_running());
        assert_eq!(server.port(), 2222);

        server.stop();
        assert!(!server.is_running());
    }
}
