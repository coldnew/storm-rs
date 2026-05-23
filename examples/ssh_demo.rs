//! SSH Demo — serve a Storm TUI app over SSH.
//!
//! Generate a host key: ssh-keygen -t ed25519 -f host_key -N ""
//! Run: cargo run --example ssh_demo --features ssh
//! Connect: ssh localhost -p 2222

use storm_rs::{Box, Text, Spinner, jsx};
use storm_rs::ssh::{StormSSHServer, SSHSession};

fn app(session: SSHSession) -> RsxNode {
    jsx! {
        <Box flexDirection="column" padding={1}>
            <Text bold color="#82AAFF">
                "Welcome to Storm over SSH!"
            </Text>
            <Text>
                {"Connected as: "} {session.username}
            </Text>
            <Text>
                {"Terminal: "}{session.width}{"x"}{session.height}
            </Text>
            <Text>
                {"From: "}{session.remote_address}
            </Text>
            <Box marginTop={1}>
                <Spinner type="dots" />
                <Text>" Storm is running"</Text>
            </Box>
            <Text dim marginTop={1}>
                "Press Ctrl+C to disconnect"
            </Text>
        </Box>
    }
}

#[tokio::main]
async fn main() {
    let server = StormSSHServer::new(2222)
        .with_host_key("./host_key")
        .authenticate(|_username, _password| true)
        .app(|session| app(session))
        .on_event(|event| {
            match event.type {
                "session-start" => println!("+ {} connected from {}", event.username, event.remote_address),
                "session-end" => println!("- {} disconnected", event.username),
                _ => {}
            }
        });

    server.listen().await.expect("Failed to start server");
    println!("Storm SSH server listening on port 2222");
    println!("Connect: ssh localhost -p 2222");
}
