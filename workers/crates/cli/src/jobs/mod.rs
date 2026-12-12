//! Job registry and runner (ADR-0004).
//!
//! Every job is an async function that returns a short summary. The runner
//! records each run in the `job_runs` collection, isolates failures and panics
//! (one job can't take down the others) and skips a run while the previous run
//! of the same job is still going.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use anyhow::Result;
use chrono::{DateTime, Utc};
use fogfree_pocketbase::Client;
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use crate::config::Config;

pub mod ingest_webcams;

/// Shared state handed to every job.
#[derive(Debug)]
pub struct Context {
    pub config: Config,
    pub pb: Client,
}

/// A boxed future, so jobs with different concrete futures fit in one table.
/// (In C# terms: every job is a `Func<Context, Task<string>>`.)
pub type JobFuture = Pin<Box<dyn Future<Output = Result<String>> + Send>>;
pub type JobFn = fn(Arc<Context>) -> JobFuture;

/// A named job and its schedule (cron with seconds: `sec min hour dom mon dow`).
#[derive(Clone, Copy)]
pub struct JobSpec {
    pub name: &'static str,
    pub schedule: &'static str,
    pub run: JobFn,
}

/// All jobs known to the binary. Later plan steps add entries here.
#[must_use]
pub fn registry() -> Vec<JobSpec> {
    vec![
        JobSpec {
            name: "heartbeat",
            schedule: "0 */5 * * * *",
            run: heartbeat,
        },
        JobSpec {
            name: "ingest-webcams",
            // MeteoSwiss cameras capture every 10 minutes; start 2 minutes
            // later so the newest image has been uploaded.
            schedule: "0 2-59/10 * * * *",
            run: ingest_webcams_job,
        },
    ]
}

/// Records that the worker process is alive, so staleness is visible (AC-05).
fn heartbeat(_ctx: Arc<Context>) -> JobFuture {
    Box::pin(async { Ok("alive".to_owned()) })
}

/// Ingests the latest MeteoSwiss webcam images (AC-06).
fn ingest_webcams_job(ctx: Arc<Context>) -> JobFuture {
    Box::pin(async move {
        // `medium` is 2961x450 px, ~160 KB: enough for fog classification.
        let source = fogfree_sources::meteoswiss::MeteoSwiss::new("medium");
        let summary = ingest_webcams::ingest(&ctx.pb, &source).await?;
        Ok(summary.to_string())
    })
}

/// Outcome of one run, as stored in `job_runs.status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    Running,
    Ok,
    Error,
}

#[derive(Serialize)]
struct NewJobRun<'a> {
    job: &'a str,
    #[serde(with = "fogfree_pocketbase::time")]
    started_at: DateTime<Utc>,
    status: RunStatus,
}

#[derive(Serialize)]
struct FinishedJobRun<'a> {
    #[serde(with = "fogfree_pocketbase::time")]
    finished_at: DateTime<Utc>,
    status: RunStatus,
    message: &'a str,
}

#[derive(Deserialize)]
struct Created {
    id: String,
}

/// Runs jobs with per-job overlap protection.
pub struct Runner {
    ctx: Arc<Context>,
    locks: HashMap<&'static str, Arc<Mutex<()>>>,
}

impl Runner {
    #[must_use]
    pub fn new(ctx: Arc<Context>, jobs: &[JobSpec]) -> Self {
        let locks = jobs
            .iter()
            .map(|j| (j.name, Arc::new(Mutex::new(()))))
            .collect();
        Self { ctx, locks }
    }

    /// Runs `job` once and returns its final status. Never panics or returns
    /// an error: failures are logged and recorded instead.
    pub async fn run(&self, job: JobSpec) -> RunStatus {
        let lock = self.locks.get(job.name).cloned().unwrap_or_default();
        // `try_lock_owned` keeps the guard alive until this function returns.
        let Ok(_guard) = lock.try_lock_owned() else {
            tracing::warn!(job = job.name, "previous run still in progress; skipping");
            return RunStatus::Running;
        };

        tracing::info!(job = job.name, "job started");
        let run_id = self.record_start(job.name).await;

        // Re-authenticate per run so a long-running process never uses an expired token.
        let cfg = &self.ctx.config;
        let (status, message) = match self
            .ctx
            .pb
            .auth_superuser(&cfg.pb_email, &cfg.pb_password)
            .await
        {
            Err(e) => (RunStatus::Error, format!("PocketBase login failed: {e}")),
            // `tokio::spawn` runs the job as its own task: a panic inside it
            // becomes a `JoinError` here instead of unwinding through the runner.
            Ok(()) => match tokio::spawn((job.run)(Arc::clone(&self.ctx))).await {
                Ok(Ok(summary)) => (RunStatus::Ok, summary),
                Ok(Err(e)) => (RunStatus::Error, format!("{e:#}")),
                Err(join) => (RunStatus::Error, format!("job panicked: {join}")),
            },
        };

        if status == RunStatus::Ok {
            tracing::info!(job = job.name, %message, "job finished");
        } else {
            tracing::error!(job = job.name, %message, "job failed");
        }
        if let Some(id) = run_id {
            self.record_finish(&id, status, &message).await;
        }
        status
    }

    async fn record_start(&self, job: &str) -> Option<String> {
        let body = NewJobRun {
            job,
            started_at: Utc::now(),
            status: RunStatus::Running,
        };
        // Recording is best effort: a PocketBase hiccup must not stop the job.
        let _ = self
            .ctx
            .pb
            .auth_superuser(&self.ctx.config.pb_email, &self.ctx.config.pb_password)
            .await;
        match self.ctx.pb.create::<_, Created>("job_runs", &body).await {
            Ok(created) => Some(created.id),
            Err(e) => {
                tracing::warn!(job, error = %e, "could not record job start");
                None
            }
        }
    }

    async fn record_finish(&self, id: &str, status: RunStatus, message: &str) {
        let message: String = message.chars().take(5000).collect();
        let body = FinishedJobRun {
            finished_at: Utc::now(),
            status,
            message: &message,
        };
        if let Err(e) = self
            .ctx
            .pb
            .update::<_, serde_json::Value>("job_runs", id, &body)
            .await
        {
            tracing::warn!(id, error = %e, "could not record job result");
        }
    }
}

#[cfg(test)]
mod tests;
