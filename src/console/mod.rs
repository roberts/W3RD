mod inspire;
mod summarize_applications;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.command("summarize_applications").hourly_at(20);
}
