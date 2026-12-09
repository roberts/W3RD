#!/usr/bin/env bash
# Move one image onto Cloud SQL, then the web service, then the worker pool.
set -euo pipefail

: "${IMAGE:?IMAGE is the Artifact Registry image to roll out}"
: "${GCP_PROJECT:?}"
: "${GCP_REGION:?}"
: "${GCP_RUN_SERVICE:?}"
: "${GCP_RUN_WORKER:?}"
: "${GCP_MIGRATE_JOB:?}"
: "${GCP_RUNTIME_SERVICE_ACCOUNT:?}"
: "${GCP_APP_URL:?}"

GCP_APP_KEY_SECRET="${GCP_APP_KEY_SECRET:-w3rd-app-key}"
GCP_DATABASE_URL_SECRET="${GCP_DATABASE_URL_SECRET:-w3rd-database-url}"
GCP_VPC_NETWORK="${GCP_VPC_NETWORK:-default}"
GCP_VPC_SUBNET="${GCP_VPC_SUBNET:-default}"

# A custom delimiter keeps APP_URL's scheme from being parsed as another variable.
env_vars="^|^APP_ENV=production|APP_DEBUG=false|APP_NAME=W3RD|APP_URL=${GCP_APP_URL}|LOG_CHANNEL=stderr|DB_CONNECTION=postgres|DB_MAX_CONNECTIONS=5|SESSION_DRIVER=database|SESSION_ENCRYPT=true|CACHE_STORE=database|QUEUE_CONNECTION=database|BROADCAST_CONNECTION=log|FILESYSTEM_DISK=local|TRUSTED_PROXIES=*|SERVER_SHUTDOWN_TIMEOUT=8|MAIL_MAILER=log|SMS_SENDER=log"
secrets="APP_KEY=${GCP_APP_KEY_SECRET}:latest,DATABASE_URL=${GCP_DATABASE_URL_SECRET}:latest"
vpc=(
    --network="${GCP_VPC_NETWORK}"
    --subnet="${GCP_VPC_SUBNET}"
    --vpc-egress=private-ranges-only
)

gcloud run jobs deploy "${GCP_MIGRATE_JOB}" \
    --project="${GCP_PROJECT}" \
    --region="${GCP_REGION}" \
    --image="${IMAGE}" \
    --service-account="${GCP_RUNTIME_SERVICE_ACCOUNT}" \
    "${vpc[@]}" \
    --tasks=1 \
    --max-retries=0 \
    --task-timeout=10m \
    --cpu=1 \
    --memory=512Mi \
    --set-env-vars="${env_vars}" \
    --set-secrets="${secrets}" \
    --args=migrate,--force \
    --quiet

gcloud run jobs execute "${GCP_MIGRATE_JOB}" \
    --project="${GCP_PROJECT}" \
    --region="${GCP_REGION}" \
    --wait \
    --quiet

gcloud run deploy "${GCP_RUN_SERVICE}" \
    --project="${GCP_PROJECT}" \
    --region="${GCP_REGION}" \
    --image="${IMAGE}" \
    --service-account="${GCP_RUNTIME_SERVICE_ACCOUNT}" \
    "${vpc[@]}" \
    --port=8080 \
    --cpu=1 \
    --memory=512Mi \
    --concurrency=80 \
    --timeout=60 \
    --min-instances=0 \
    --max-instances=2 \
    --startup-probe="httpGet.path=/up,httpGet.port=8080,initialDelaySeconds=0,timeoutSeconds=4,periodSeconds=5,failureThreshold=12" \
    --allow-unauthenticated \
    --set-env-vars="${env_vars}" \
    --set-secrets="${secrets}" \
    --quiet

url="$(gcloud run services describe "${GCP_RUN_SERVICE}" \
    --project="${GCP_PROJECT}" \
    --region="${GCP_REGION}" \
    --format='value(status.url)')"
curl --fail --show-error --retry 12 --retry-delay 5 --retry-all-errors "${url}/up"

gcloud run worker-pools deploy "${GCP_RUN_WORKER}" \
    --project="${GCP_PROJECT}" \
    --region="${GCP_REGION}" \
    --image="${IMAGE}" \
    --service-account="${GCP_RUNTIME_SERVICE_ACCOUNT}" \
    "${vpc[@]}" \
    --cpu=1 \
    --memory=512Mi \
    --instances=1 \
    --set-env-vars="${env_vars}" \
    --set-secrets="${secrets}" \
    --args=queue:work \
    --quiet
