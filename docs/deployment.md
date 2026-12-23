# Production on Google Cloud

W3RD production is one container image in one region. Cloud Run serves HTTP, a Cloud Run worker pool runs the queue, and a Cloud Run job applies migrations. PostgreSQL is Cloud SQL. Sessions, cache, and the queue use that database, so each instance can start and stop without local state.

Pull requests stay on the CI workflow in `.github/workflows/ci.yml`. That workflow has no deploy credentials. A push to `main` runs those checks first. Deploy starts only after the Rust and frontend jobs succeed for that commit. A manual run deploys only a commit that already has a successful CI run on `main`. Until the repository variables below are set, the deploy workflow reports that it is waiting and does not build an image.

## The image

`Containerfile` builds the Tailwind assets, compiles the release binary `w3rd`, and copies in `resources/views/` and `public/`. The process runs as the user `w3rd`. `container/entrypoint.sh` is copied into the image. It maps Cloud Run's `PORT` onto `SERVER_PORT`, listens on `0.0.0.0`, and sets `SERVER_SHUTDOWN_TIMEOUT` to 8 seconds. Cloud Run sends `SIGKILL` about 10 seconds after `SIGTERM`, and the framework spends that timeout draining in-flight work.

Podman is the builder for this project. It is open source, it runs without a daemon, and a rootless build on a workstation produces the same OCI image that Cloud Run starts. The file is named `Containerfile` so Podman finds it on its own:

```bash
podman build --tag w3rd:local .
```

GitHub Actions in this phase still uses the Docker engine that the hosted runner provides. The deploy workflow passes `--file Containerfile` so that engine builds this file. The runner does not install a second builder. Cloud Run receives the pushed digest and runs it the same way either tool would have built it.

The long-term host is the homelab described in [drewroberts/homelab](https://github.com/drewroberts/homelab). That repository is a single K3s cluster across Arch Linux desktops. Traefik is the ingress and terminates TLS with cert-manager and Let's Encrypt. Podman builds the images. K3s runs the pods with containerd. Tailscale carries management access, NFS holds persistent disks, and ArgoCD pulls the desired state from Git. Prometheus, Loki, and Grafana watch the cluster. Application repos in that standard ship a `Containerfile`, listen on port 8080, and run as a non-root user. This image already does those two things. The homelab manifests, and the UID 1000 those manifests expect, arrive with the move onto that cluster. This phase keeps the Google Cloud rollout.

The same image runs three ways:

| Process | Cloud Run resource | Arguments |
| --- | --- | --- |
| Web | Service `w3rd` | none |
| Queue | Worker pool `w3rd-worker` | `queue:work` |
| Migrations | Job `w3rd-migrate` | `migrate --force` |

A Cloud Run service throttles CPU between requests and must listen for HTTP, so the queue is a worker pool. `.github/scripts/rollout.sh` updates the migrate job, runs it to completion, deploys the web service, requests `GET /up`, then updates the worker pool to the same image. The deploy workflow is the caller. `.dockerignore` excludes `.github`, so the script stays out of the image. `/up` answers once the process is listening. The database pool opens on the first query.

Migrations are forward-only. A bad release is rolled back by deploying the previous image digest. The database schema stays at the migrated version, so a release has to tolerate the schema it leaves behind.

Local disk inside the container is wiped when an instance is replaced. Leave uploads off that disk. The media section below is the path for files.

## Application settings

Production values are set by `.github/scripts/rollout.sh`. Secrets come from Secret Manager. Everything else is plain configuration.

| Variable | Production value |
| --- | --- |
| `APP_ENV` | `production` |
| `APP_DEBUG` | `false` |
| `APP_NAME` | `W3RD` |
| `APP_URL` | `https://w3rd.io` |
| `MAIL_FROM_ADDRESS` | `smith@W3RD.io` |
| `MAIL_FROM_NAME` | `W3RD Smith` |
| `APP_KEY` | Secret Manager `w3rd-app-key` |
| `DATABASE_URL` | Secret Manager `w3rd-database-url` |
| `DB_CONNECTION` | `postgres` |
| `DB_MAX_CONNECTIONS` | `5` |
| `SESSION_DRIVER` | `database` |
| `SESSION_ENCRYPT` | `true` |
| `CACHE_STORE` | `database` |
| `QUEUE_CONNECTION` | `database` |
| `FILESYSTEM_DISK` | `local` |
| `TRUSTED_PROXIES` | `*` |
| `LOG_CHANNEL` | `stderr` |
| `SERVER_SHUTDOWN_TIMEOUT` | `8` |
| `SERVER_IDLE_TIMEOUT` | `75` (framework default) |

`APP_DEBUG=false` keeps error pages free of the route and the request. `SESSION_ENCRYPT=true` encrypts session rows in Postgres. `LOG_CHANNEL=stderr` is what Cloud Logging collects. Laravel for Rust 0.3 closes a connection that sends no request for 75 seconds. Active requests, event streams, and upgraded connections stay open. Keep `SERVER_IDLE_TIMEOUT` above the proxy's upstream idle timeout, or set it to `0` to leave idle connections open. A CSRF mismatch is HTTP 403 with the response header `X-CSRF-Error: token-mismatch`.

`TRUSTED_PROXIES` is required when `APP_ENV=production`. The application refuses to start without it. `*` trusts the proxy that called the container, which is Cloud Run. When a CDN is placed in front of Cloud Run, replace `*` with the proxy networks so the client address is the one before those hops. On a developer machine the variable stays empty, and forwarded headers are ignored.

The web service allows unauthenticated requests so the public landing page loads. It uses at most 2 instances, 1 CPU, 512Mi of memory, and concurrency 80. The worker pool runs 1 instance. With `DB_MAX_CONNECTIONS=5`, the ceiling is 2 web instances, 1 worker, and 1 migrate task: 20 connections, under a Cloud SQL `max_connections` of 100.

## Several public hosts

Spec 003 serves `w3rd.io`, `foid.farm`, and `fee.farm` from this one Cloud Run service. `w3rd.io` is the CRM host (`CRM_HOST`). A session there is for a director, member, or intern of W3RD frens, or for the superadmin, who can manage every team on that host. The farms are team admin hosts stored on Foid Farm and Fee Farm. The application reads the request `Host` and does not hardcode those farm hostnames. It does not need a second service, image, or database. This section is the production layout for that spec. It is not applied until the spec is accepted and the load balancer below is created.

Use one global external Application Load Balancer in front of service `w3rd`. Google recommends that for production custom domains. Cloud Run domain mapping remains Preview and is not the path for these apex names. One serverless NEG in `us-central1` points at the service. One URL map sends every host to that backend. The load balancer preserves the `Host` header.

TLS is one Google-managed certificate that lists `w3rd.io`, `foid.farm`, and `fee.farm`. Reserve one global static address and point each apex at it with `A` and `AAAA` records. An apex is not a CNAME. The certificate stays provisioning until those records point at the load balancer, often about 15 minutes and at most about 24 hours. Redirect `www` to the bare host at the load balancer so the application only sees the bare host. If a domain publishes a CAA record, allow `pki.goog`.

After the certificate is active, set the Cloud Run service ingress to internal and cloud load balancing so the `*.run.app` address is not a second public door. Keep `TRUSTED_PROXIES=*`. Set `CRM_HOST` to `w3rd.io`. `APP_URL` stays the `https://w3rd.io` origin. Every message is sent as W3RD Smith at `smith@W3RD.io`. DNS for `w3rd.io` must authorize that sender. A link for `foid.farm` or `fee.farm`, or for a child team that farm approved, uses that farm. A link for any other team uses `w3rd.io`. `GCP_APP_URL` in the rollout is the `w3rd.io` origin.

## One-time project setup

Pick one region and use it for Artifact Registry, Cloud SQL, and Cloud Run. The examples use `us-central1` and a project id of `w3rd-prod`. The Workload Identity provider uses the project number, which is different from the project id.

Enable the APIs:

```bash
gcloud services enable \
    run.googleapis.com \
    sqladmin.googleapis.com \
    secretmanager.googleapis.com \
    artifactregistry.googleapis.com \
    iamcredentials.googleapis.com \
    compute.googleapis.com \
    servicenetworking.googleapis.com \
    cloudscheduler.googleapis.com \
    --project=w3rd-prod
```

Create the registry and the two service accounts. `w3rd-deployer` pushes images and updates Cloud Run. `w3rd-run` is the identity of the web service, the worker, and the migrate job.

```bash
gcloud artifacts repositories create w3rd \
    --repository-format=docker \
    --location=us-central1 \
    --description="W3RD images" \
    --project=w3rd-prod

gcloud iam service-accounts create w3rd-deployer --display-name="W3RD deploy" --project=w3rd-prod
gcloud iam service-accounts create w3rd-run --display-name="W3RD runtime" --project=w3rd-prod

gcloud projects add-iam-policy-binding w3rd-prod \
    --member="serviceAccount:w3rd-deployer@w3rd-prod.iam.gserviceaccount.com" \
    --role=roles/artifactregistry.writer

gcloud projects add-iam-policy-binding w3rd-prod \
    --member="serviceAccount:w3rd-deployer@w3rd-prod.iam.gserviceaccount.com" \
    --role=roles/run.admin

gcloud iam service-accounts add-iam-policy-binding \
    w3rd-run@w3rd-prod.iam.gserviceaccount.com \
    --member="serviceAccount:w3rd-deployer@w3rd-prod.iam.gserviceaccount.com" \
    --role=roles/iam.serviceAccountUser \
    --project=w3rd-prod
```

Give GitHub Actions a Workload Identity pool that accepts tokens only from `roberts/W3RD` on `refs/heads/main`. No JSON key is created.

```bash
PROJECT_NUMBER="$(gcloud projects describe w3rd-prod --format='value(projectNumber)')"

gcloud iam workload-identity-pools create github \
    --location=global \
    --display-name="GitHub" \
    --project=w3rd-prod

gcloud iam workload-identity-pools providers create-oidc github \
    --location=global \
    --workload-identity-pool=github \
    --display-name="GitHub" \
    --attribute-mapping="google.subject=assertion.sub,attribute.repository=assertion.repository,attribute.ref=assertion.ref" \
    --attribute-condition="assertion.repository=='roberts/W3RD' && assertion.ref=='refs/heads/main'" \
    --issuer-uri="https://token.actions.githubusercontent.com" \
    --project=w3rd-prod

gcloud iam service-accounts add-iam-policy-binding \
    w3rd-deployer@w3rd-prod.iam.gserviceaccount.com \
    --role=roles/iam.workloadIdentityUser \
    --member="principalSet://iam.googleapis.com/projects/${PROJECT_NUMBER}/locations/global/workloadIdentityPools/github/attribute.repository/roberts/W3RD" \
    --project=w3rd-prod
```

The provider resource name, which the GitHub variable needs, is:

```text
projects/PROJECT_NUMBER/locations/global/workloadIdentityPools/github/providers/github
```

### Cloud SQL for PostgreSQL

The instance has a private IP on the `default` VPC, public IP left off, zonal availability, backups, and point-in-time recovery. Private services access is created once per VPC.

```bash
gcloud compute addresses create google-managed-services-default \
    --global \
    --purpose=VPC_PEERING \
    --prefix-length=16 \
    --network=default \
    --project=w3rd-prod

gcloud services vpc-peerings connect \
    --service=servicenetworking.googleapis.com \
    --ranges=google-managed-services-default \
    --network=default \
    --project=w3rd-prod

gcloud sql instances create w3rd \
    --database-version=POSTGRES_18 \
    --edition=enterprise \
    --tier=db-custom-1-3840 \
    --region=us-central1 \
    --availability-type=zonal \
    --network=default \
    --no-assign-ip \
    --enable-point-in-time-recovery \
    --backup-start-time=07:00 \
    --storage-auto-increase \
    --database-flags=max_connections=100 \
    --project=w3rd-prod

gcloud sql databases create w3rd --instance=w3rd --project=w3rd-prod
gcloud sql users create w3rd --instance=w3rd --password='CHOOSE_A_PASSWORD' --project=w3rd-prod
```

Cloud Run reaches that private address with Direct VPC egress (`--network=default`, `--subnet=default`, `--vpc-egress=private-ranges-only`). The database URL uses the private IP and port 5432:

```bash
gcloud sql instances describe w3rd --project=w3rd-prod --format="yaml(ipAddresses)"
```

Use the address whose type is `PRIVATE`:

```text
postgres://w3rd:PASSWORD@10.x.x.x:5432/w3rd
```

Percent-encode any reserved character in the password. Keep the URL in Secret Manager, not in GitHub.

```bash
printf '%s' 'postgres://w3rd:PASSWORD@10.x.x.x:5432/w3rd' \
    | gcloud secrets create w3rd-database-url --data-file=- --replication-policy=automatic --project=w3rd-prod

cargo run -- key:generate --show
printf '%s' 'base64:THE_GENERATED_KEY' \
    | gcloud secrets create w3rd-app-key --data-file=- --replication-policy=automatic --project=w3rd-prod

for secret in w3rd-database-url w3rd-app-key; do
    gcloud secrets add-iam-policy-binding "${secret}" \
        --member="serviceAccount:w3rd-run@w3rd-prod.iam.gserviceaccount.com" \
        --role=roles/secretmanager.secretAccessor \
        --project=w3rd-prod
done
```

Generate `APP_KEY` once. Replacing it logs every session out.

## Repository variables

In the GitHub repository settings, add these Actions variables. They are names and addresses, not secrets. The deploy workflow reads them. A manual run from a branch other than `main` fails at Google, because the identity pool accepts only `refs/heads/main`.

| Variable | Example |
| --- | --- |
| `GCP_WORKLOAD_IDENTITY_PROVIDER` | `projects/123/locations/global/workloadIdentityPools/github/providers/github` |
| `GCP_DEPLOYER_SERVICE_ACCOUNT` | `w3rd-deployer@w3rd-prod.iam.gserviceaccount.com` |
| `GCP_PROJECT` | `w3rd-prod` |
| `GCP_REGION` | `us-central1` |
| `GCP_ARTIFACT_REPOSITORY` | `w3rd` |
| `GCP_RUN_SERVICE` | `w3rd` |
| `GCP_RUN_WORKER` | `w3rd-worker` |
| `GCP_MIGRATE_JOB` | `w3rd-migrate` |
| `GCP_RUNTIME_SERVICE_ACCOUNT` | `w3rd-run@w3rd-prod.iam.gserviceaccount.com` |
| `GCP_APP_URL` | `https://w3rd.io` |

Optional variables have defaults in `.github/scripts/rollout.sh`: `GCP_APP_KEY_SECRET` (`w3rd-app-key`), `GCP_DATABASE_URL_SECRET` (`w3rd-database-url`), `GCP_VPC_NETWORK` (`default`), and `GCP_VPC_SUBNET` (`default`).

After the variables are saved, a green CI run on `main` builds `REGION-docker.pkg.dev/PROJECT/w3rd/w3rd:COMMIT_SHA`, runs migrations, and shifts the service and the worker onto that digest. `workflow_dispatch` deploys that same way for a commit CI has already passed. An in-progress production deploy is left running when another one is queued. If a newer commit is already on `main` when an older CI run finishes, that older deploy stops before it builds.

`main` should accept changes only through a pull request, with the `Rust` and `Frontend` checks required and the branch required to be up to date. Force pushes and deletion stay off, including for admins. Applying that rule needs a signed-in `gh` session, which this environment does not have:

```bash
gh api --method PUT repos/roberts/W3RD/branches/main/protection --input - <<'EOF'
{
  "required_status_checks": {
    "strict": true,
    "checks": [
      {"context": "Rust"},
      {"context": "Frontend"}
    ]
  },
  "enforce_admins": true,
  "required_pull_request_reviews": {
    "required_approving_review_count": 0
  },
  "restrictions": null,
  "allow_force_pushes": false,
  "allow_deletions": false
}
EOF
```

Map the service's `*.run.app` URL to the real hostname, then set `GCP_APP_URL` to that `https://` origin before the first deploy that sends mail or builds links outside a request.

## Rollback

List revisions, send all traffic to the previous web revision, and deploy that same digest to the worker pool:

```bash
gcloud run revisions list --service=w3rd --region=us-central1 --project=w3rd-prod

gcloud run services update-traffic w3rd \
    --region=us-central1 \
    --project=w3rd-prod \
    --to-revisions=REVISION=100

gcloud run worker-pools deploy w3rd-worker \
    --region=us-central1 \
    --project=w3rd-prod \
    --image=us-central1-docker.pkg.dev/w3rd-prod/w3rd/w3rd:PREVIOUS_SHA
```

## Scheduler

Add a schedule job when the application has scheduled tasks. It is a second Cloud Run job that runs `schedule:run`, started every minute by Cloud Scheduler. Leave it out while nothing is scheduled.

```bash
gcloud run jobs deploy w3rd-schedule \
    --image=IMAGE \
    --region=us-central1 \
    --project=w3rd-prod \
    --service-account=w3rd-run@w3rd-prod.iam.gserviceaccount.com \
    --network=default \
    --subnet=default \
    --vpc-egress=private-ranges-only \
    --args=schedule:run \
    --set-secrets=APP_KEY=w3rd-app-key:latest,DATABASE_URL=w3rd-database-url:latest

gcloud scheduler jobs create http w3rd-schedule \
    --location=us-central1 \
    --project=w3rd-prod \
    --schedule="* * * * *" \
    --uri="https://run.googleapis.com/v2/projects/w3rd-prod/locations/us-central1/jobs/w3rd-schedule:run" \
    --http-method=POST \
    --oauth-service-account-email=w3rd-deployer@w3rd-prod.iam.gserviceaccount.com
```

The scheduler service account needs `roles/run.developer` on that job, or `roles/run.admin` if the deployer account is reused as above.

## Media

Images and video wait for their own specification. When that specification is accepted:

- Enable the `s3` feature of `laravel-rust`. The `AWS_*` variables are the framework's names for an S3-compatible disk. The bucket is Cloud Storage, at `https://storage.googleapis.com`, with an HMAC key in Secret Manager.
- Put public marketing images and video in a separate bucket behind a Cloud CDN backend bucket, and set `AWS_URL` to that CDN host.
- Send video uploads with `temporary_upload_url` so the bytes go to the bucket directly.
- Cloud CDN signed URLs are a different mechanism from `temporary_url` and need their own specification before private files are cached at the edge.

`FILESYSTEM_DISK` stays `local` until that work lands.