use super::*;
use serde_json::json;
use wiremock::matchers::{body_partial_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

async fn pocketbase() -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/collections/_superusers/auth-with-password"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "token": "t" })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/collections/job_runs/records"))
        .and(body_partial_json(json!({ "status": "running" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "id": "run1" })))
        .expect(1)
        .mount(&server)
        .await;
    server
}

fn runner(server: &MockServer, job: JobSpec) -> Runner {
    let config = Config {
        pb_url: server.uri(),
        pb_email: "w".into(),
        pb_password: "p".into(),
    };
    let ctx = Arc::new(Context {
        pb: Client::new(&server.uri()),
        config,
    });
    Runner::new(ctx, &[job])
}

async fn expect_finish(server: &MockServer, status: &str, message: &str) {
    Mock::given(method("PATCH"))
        .and(path("/api/collections/job_runs/records/run1"))
        .and(body_partial_json(
            json!({ "status": status, "message": message }),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "id": "run1" })))
        .expect(1)
        .mount(server)
        .await;
}

fn ok_job(_: Arc<Context>) -> JobFuture {
    Box::pin(async { Ok("done 3 things".to_owned()) })
}

fn failing_job(_: Arc<Context>) -> JobFuture {
    Box::pin(async { Err(anyhow::anyhow!("source unreachable")) })
}

fn panicking_job(_: Arc<Context>) -> JobFuture {
    Box::pin(async { panic!("boom") })
}

// covers: REQ-0001/AC-06 (scheduled jobs are recorded and isolated)
#[tokio::test]
async fn successful_run_is_recorded_as_ok() {
    let server = pocketbase().await;
    expect_finish(&server, "ok", "done 3 things").await;
    let job = JobSpec {
        name: "t",
        schedule: "* * * * * *",
        run: ok_job,
    };

    assert_eq!(runner(&server, job).run(job).await, RunStatus::Ok);
}

#[tokio::test]
async fn error_is_recorded_not_propagated() {
    let server = pocketbase().await;
    expect_finish(&server, "error", "source unreachable").await;
    let job = JobSpec {
        name: "t",
        schedule: "* * * * * *",
        run: failing_job,
    };

    assert_eq!(runner(&server, job).run(job).await, RunStatus::Error);
}

#[tokio::test]
async fn panic_is_contained_and_recorded() {
    let server = pocketbase().await;
    Mock::given(method("PATCH"))
        .and(path("/api/collections/job_runs/records/run1"))
        .and(body_partial_json(json!({ "status": "error" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "id": "run1" })))
        .expect(1)
        .mount(&server)
        .await;
    let job = JobSpec {
        name: "t",
        schedule: "* * * * * *",
        run: panicking_job,
    };

    assert_eq!(runner(&server, job).run(job).await, RunStatus::Error);
}

#[test]
fn registry_names_are_unique_and_schedules_parse() {
    let jobs = registry();
    let mut names: Vec<_> = jobs.iter().map(|j| j.name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), jobs.len());
    for j in &jobs {
        assert!(
            tokio_cron_scheduler::Job::new(j.schedule, |_, _| {}).is_ok(),
            "bad schedule for {}",
            j.name
        );
    }
}
