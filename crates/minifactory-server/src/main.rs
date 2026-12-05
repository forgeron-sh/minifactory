//! `minifactory-server`: creates a data directory, its projects and tokens, and serves
//! them (DEC-0104).

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand, ValueEnum};
use minifactory_protocol::TokenKind;
use minifactory_server::Server;
use minifactory_server::config::Config;

#[derive(Parser)]
#[command(
    name = "minifactory-server",
    version,
    about = "The factory's server (DEC-0104)."
)]
struct Cli {
    /// The server's data directory.
    #[arg(long, global = true, default_value = ".")]
    data: PathBuf,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Creates a data directory and prints the owner token, once.
    Init { dir: PathBuf },
    #[command(subcommand)]
    Project(ProjectCommand),
    #[command(subcommand)]
    Token(TokenCommand),
    #[command(subcommand)]
    Owner(OwnerCommand),
    /// Copies every project of the data directory, running or not, into an empty
    /// directory. Restoring is copying that directory back.
    Backup { dir: PathBuf },
    /// Serves the data directory as its server.toml says.
    Serve,
}

#[derive(Subcommand)]
enum ProjectCommand {
    /// Adds a project, served at /p/<slug>.
    Create {
        slug: String,
        /// The GitHub repository of its code, as owner/name.
        #[arg(long)]
        repository: Option<String>,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum MintedKind {
    Human,
    Runner,
}

#[derive(Subcommand)]
enum TokenCommand {
    /// Mints a token for the projects named, and prints it once.
    Mint {
        #[arg(long, value_enum)]
        kind: MintedKind,
        #[arg(long)]
        name: String,
        #[arg(long = "project", required = true)]
        projects: Vec<String>,
    },
    /// Revokes a token by its id.
    Revoke { id: String },
}

#[derive(Subcommand)]
enum OwnerCommand {
    /// Revokes the owner token and prints a new one: for a lost owner token.
    Reset,
}

/// The error and its cause on one line, whatever the environment asks of backtraces.
#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Init { dir } => {
            let minted = Server::init(&dir)?;
            println!("{}", minted.token);
            eprintln!(
                "created {}: the owner token above ({}) is shown once",
                dir.display(),
                minted.id
            );
        }
        Commands::Project(ProjectCommand::Create { slug, repository }) => {
            Server::open(&cli.data)?.create_project(&slug, repository.as_deref())?;
            eprintln!("created project {slug}");
        }
        Commands::Token(TokenCommand::Mint {
            kind,
            name,
            projects,
        }) => {
            let kind = match kind {
                MintedKind::Human => TokenKind::Human,
                MintedKind::Runner => TokenKind::Runner,
            };
            let minted = Server::open(&cli.data)?.mint(kind, &name, &projects, None)?;
            println!("{}", minted.token);
            eprintln!("minted {}: the token above is shown once", minted.id);
        }
        Commands::Token(TokenCommand::Revoke { id }) => {
            Server::open(&cli.data)?.revoke(&id)?;
            eprintln!("revoked {id}");
        }
        Commands::Owner(OwnerCommand::Reset) => {
            let minted = Server::open(&cli.data)?.owner_reset()?;
            println!("{}", minted.token);
            eprintln!(
                "every owner token is revoked; the new one above ({}) is shown once",
                minted.id
            );
        }
        Commands::Backup { dir } => {
            let manifest = minifactory_server::backup::backup(&cli.data, &dir)?;
            eprintln!(
                "backed up {} project(s) into {}",
                manifest.projects.len(),
                dir.display()
            );
        }
        Commands::Serve => {
            let config = Config::read(&cli.data)?;
            let mut server = Server::open(&cli.data)?;
            if let Some(github) = &config.github {
                let backend = minifactory_server::github::GitHub::new(github)
                    .context("the GitHub App in server.toml")?;
                server.set_code_backend(Arc::new(backend));
            }
            server.set_checks(config.checks());
            server.set_sweep(config.sweep_every());
            let server = Arc::new(server);
            server.open_projects().context("opening the projects")?;
            let scheme = if config.tls.is_some() {
                "https"
            } else {
                "http"
            };
            eprintln!(
                "serving {} on {scheme}://{}",
                cli.data.display(),
                config.listen
            );
            minifactory_server::http::serve(server, &config, async {
                // Without a signal handler the server runs until it is killed.
                if tokio::signal::ctrl_c().await.is_err() {
                    std::future::pending::<()>().await;
                }
            })
            .await
            .context("serve")?;
        }
    }
    Ok(())
}
