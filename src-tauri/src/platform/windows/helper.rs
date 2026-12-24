//! How Jack's helper program, the AI engine, runs on Windows.

use tokio::process::{Child, Command};

/// No black window, and less important than the app the person is using.
pub fn in_background(command: &mut Command) {
    command.creation_flags(0x0800_0000 | 0x0000_4000);
}

/// Makes Windows end the engine if Jack crashes, so it can never keep the graphics card.
pub fn end_with_jack(child: &Child) {
    use std::sync::OnceLock;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::JobObjects::*;
    static JOB: OnceLock<Option<isize>> = OnceLock::new();
    // SAFETY: plain Windows calls on our own handles. The job stays open as long as Jack runs.
    unsafe {
        let job = JOB.get_or_init(|| {
            let job = CreateJobObjectW(None, None).ok()?;
            let mut rules = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            rules.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let size = size_of_val(&rules) as u32;
            SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                &raw const rules as _,
                size,
            )
            .ok()?;
            Some(job.0 as isize)
        });
        if let (Some(job), Some(child)) = (job, child.raw_handle()) {
            let _ = AssignProcessToJobObject(HANDLE(*job as _), HANDLE(child as _));
        }
    }
}
