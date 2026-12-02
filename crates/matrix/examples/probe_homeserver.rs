use std::{env, process::ExitCode};

use matrix_workspace_matrix::probe_homeserver;

#[tokio::main]
async fn main() -> ExitCode {
    let Some(server) = env::args().nth(1) else {
        eprintln!(
            "usage: cargo run -p matrix-workspace-matrix --example probe_homeserver -- <server-name-or-url>"
        );
        return ExitCode::from(2);
    };

    match probe_homeserver(&server).await {
        Ok(result) => {
            println!("resolved homeserver: {}", result.resolved_homeserver());
            println!(
                "supported versions: {}",
                result.supported_versions().join(", ")
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("homeserver probe failed: {error}");
            ExitCode::FAILURE
        }
    }
}
