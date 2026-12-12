//! `fogfree`: the worker binary (ADR-0004).
//!
//! `fogfree run` schedules all jobs in-process; `fogfree job <name>` runs one
//! job once (for debugging).

mod config;
mod jobs;

use std::sync::Arc;

use anyhow::{Context as _, Result, bail};
use clap::{Parser, Subcommand};
use tokio_cron_scheduler::{Job, JobScheduler};
use tracing_subscriber::EnvFilter;

use crate::config::Config;
use crate::jobs::{Context, RunStatus, Runner};

#[derive(Debug, Parser)]
#[command(name = "fogfree", version, about = "fogfree background workers")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Check that the binary starts and logging works.
    Health,
    /// Run the scheduler with all jobs until stopped (Ctrl-C / SIGTERM).
    Run,
    /// Run a single job once and exit.
    Job {
        /// Job name, see `fogfree jobs`.
        name: String,
    },
    /// List the known jobs and their schedules.
    Jobs,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    match Cli::parse().command {
        Command::Health => {
            tracing::info!(version = env!("CARGO_PKG_VERSION"), "fogfree is healthy");
        }
        Command::Jobs => {
            for j in jobs::registry() {
                println!("{:<20} {}", j.name, j.schedule);
            }
        }
        Command::Job { name } => {
            let job = jobs::registry()
                .into_iter()
                .find(|j| j.name == name)
                .with_context(|| format!("unknown job '{name}'"))?;
            let runner = Runner::new(context()?, &[job]);
            if runner.run(job).await != RunStatus::Ok {
                bail!("job '{name}' did not succeed");
            }
        }
        Command::Run => run_scheduler().await?,
    }
    Ok(())
}

fn context() -> Result<Arc<Context>> {
    let config = Config::from_env()?;
    let pb = fogfree_pocketbase::Client::new(&config.pb_url);
    Ok(Arc::new(Context { config, pb }))
}

async fn run_scheduler() -> Result<()> {
    let specs = jobs::registry();
    let runner = Arc::new(Runner::new(context()?, &specs));
    let mut scheduler = JobScheduler::new().await?;

    for spec in specs {
        let runner = Arc::clone(&runner);
        scheduler
            .add(Job::new_async(spec.schedule, move |_id, _sched| {
                let runner = Arc::clone(&runner);
                Box::pin(async move {
                    runner.run(spec).await;
                })
            })?)
            .await?;
        tracing::info!(job = spec.name, schedule = spec.schedule, "scheduled");
    }

    scheduler.start().await?;
    shutdown_signal().await;
    tracing::info!("shutting down");
    scheduler.shutdown().await?;
    Ok(())
}

async fn shutdown_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let mut term = signal(SignalKind::terminate()).expect("SIGTERM handler");
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = term.recv() => {}
        }
    }
    #[cfg(not(unix))]
    let _ = tokio::signal::ctrl_c().await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }
}
