use laravel::console::command;

/// Send the daily application summary when the Eastern clock has reached 16:20.
#[command("summarize_applications")]
async fn summarize_applications() -> laravel::Result<()> {
    crate::actions::summaries::send_due().await
}
