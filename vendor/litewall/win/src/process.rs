use crate::error::hr;
use crate::handles::OwnedHandle;
use litewall_core::Json;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::ProcessStatus::{
    EmptyWorkingSet, GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
    PROCESS_MEMORY_COUNTERS_EX2,
};
use windows::Win32::System::Memory::{GetProcessHeap, HeapCompact, HEAP_FLAGS};
use windows::Win32::System::Threading::{
    GetCurrentProcess, GetProcessHandleCount, GetProcessIoCounters, GetProcessTimes, IO_COUNTERS,
};

#[derive(Debug, Clone, Copy, Default)]
pub struct ProcessSample {
    pub cpu_100ns: u64,
    pub working_set_bytes: u64,
    pub private_bytes: u64,
    pub private_working_set_bytes: u64,
    pub private_working_set_available: bool,
    pub pagefile_usage_bytes: u64,
    pub peak_commit_bytes: u64,
    pub peak_working_set_bytes: u64,
    pub quota_paged_pool_bytes: u64,
    pub quota_nonpaged_pool_bytes: u64,
    pub page_fault_count: u32,
    pub read_bytes: u64,
    pub write_bytes: u64,
    pub handle_count: u32,
    pub gdi_objects: u32,
    pub user_objects: u32,
}

fn ticks(value: windows::Win32::Foundation::FILETIME) -> u64 {
    (u64::from(value.dwHighDateTime) << 32) | u64::from(value.dwLowDateTime)
}

pub fn find_process_id(name: &str) -> u32 {
    let Ok(snapshot) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }) else {
        return 0;
    };
    let Some(snapshot) = OwnedHandle::new(snapshot) else {
        return 0;
    };
    let mut entry = PROCESSENTRY32W {
        dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    if unsafe { Process32FirstW(snapshot.get(), &mut entry) }.is_err() {
        return 0;
    }
    loop {
        let file = crate::strings::to_utf8_lossy(&entry.szExeFile);
        if crate::strings::eq_ignore_case(&file, name) {
            return entry.th32ProcessID;
        }
        if unsafe { Process32NextW(snapshot.get(), &mut entry) }.is_err() {
            break;
        }
    }
    0
}

pub fn sample_process(process: HANDLE) -> Option<ProcessSample> {
    let extended_size = std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32;
    let mut extended = PROCESS_MEMORY_COUNTERS_EX2 {
        cb: extended_size,
        ..Default::default()
    };
    let extended_available = unsafe {
        GetProcessMemoryInfo(
            process,
            &mut extended as *mut PROCESS_MEMORY_COUNTERS_EX2 as *mut PROCESS_MEMORY_COUNTERS,
            extended_size,
        )
    }
    .is_ok();
    let mut fallback = PROCESS_MEMORY_COUNTERS_EX {
        cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
        ..Default::default()
    };
    if !extended_available
        && unsafe {
            GetProcessMemoryInfo(
                process,
                &mut fallback as *mut PROCESS_MEMORY_COUNTERS_EX as *mut PROCESS_MEMORY_COUNTERS,
                std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
            )
        }
        .is_err()
    {
        return None;
    }
    let mut created = windows::Win32::Foundation::FILETIME::default();
    let mut exited = windows::Win32::Foundation::FILETIME::default();
    let mut kernel = windows::Win32::Foundation::FILETIME::default();
    let mut user = windows::Win32::Foundation::FILETIME::default();
    let mut io = IO_COUNTERS::default();
    let mut handles = 0u32;
    if unsafe { GetProcessTimes(process, &mut created, &mut exited, &mut kernel, &mut user) }
        .is_err()
        || unsafe { GetProcessIoCounters(process, &mut io) }.is_err()
        || unsafe { GetProcessHandleCount(process, &mut handles) }.is_err()
    {
        return None;
    }
    let (
        working_set,
        private,
        pagefile,
        peak_commit,
        peak_working,
        quota_paged,
        quota_nonpaged,
        faults,
        private_ws,
    ) = if extended_available {
        (
            extended.WorkingSetSize as u64,
            extended.PrivateUsage as u64,
            extended.PagefileUsage as u64,
            extended.PeakPagefileUsage as u64,
            extended.PeakWorkingSetSize as u64,
            extended.QuotaPagedPoolUsage as u64,
            extended.QuotaNonPagedPoolUsage as u64,
            extended.PageFaultCount,
            Some(extended.PrivateWorkingSetSize as u64),
        )
    } else {
        (
            fallback.WorkingSetSize as u64,
            fallback.PrivateUsage as u64,
            fallback.PagefileUsage as u64,
            fallback.PeakPagefileUsage as u64,
            fallback.PeakWorkingSetSize as u64,
            fallback.QuotaPagedPoolUsage as u64,
            fallback.QuotaNonPagedPoolUsage as u64,
            fallback.PageFaultCount,
            None,
        )
    };
    Some(ProcessSample {
        cpu_100ns: ticks(kernel) + ticks(user),
        working_set_bytes: working_set,
        private_bytes: private,
        private_working_set_available: private_ws.is_some(),
        private_working_set_bytes: private_ws.unwrap_or(0),
        pagefile_usage_bytes: pagefile,
        peak_commit_bytes: peak_commit,
        peak_working_set_bytes: peak_working,
        quota_paged_pool_bytes: quota_paged,
        quota_nonpaged_pool_bytes: quota_nonpaged,
        page_fault_count: faults,
        read_bytes: io.ReadTransferCount,
        write_bytes: io.WriteTransferCount,
        handle_count: handles,
        gdi_objects: unsafe {
            windows::Win32::System::Threading::GetGuiResources(
                process,
                windows::Win32::System::Threading::GR_GDIOBJECTS,
            )
        },
        user_objects: unsafe {
            windows::Win32::System::Threading::GetGuiResources(
                process,
                windows::Win32::System::Threading::GR_USEROBJECTS,
            )
        },
    })
}

pub fn process_sample_json(sample: &ProcessSample) -> Json {
    let mut value = Json::object();
    value
        .set("cpu_total_100ns", sample.cpu_100ns as f64)
        .set("working_set_bytes", sample.working_set_bytes as f64)
        .set("private_commit_bytes", sample.private_bytes as f64)
        .set(
            "private_working_set_bytes",
            if sample.private_working_set_available {
                Json::Number(sample.private_working_set_bytes as f64)
            } else {
                Json::Null
            },
        )
        .set("pagefile_usage_bytes", sample.pagefile_usage_bytes as f64)
        .set("peak_commit_bytes", sample.peak_commit_bytes as f64)
        .set(
            "peak_working_set_bytes",
            sample.peak_working_set_bytes as f64,
        )
        .set(
            "quota_paged_pool_bytes",
            sample.quota_paged_pool_bytes as f64,
        )
        .set(
            "quota_nonpaged_pool_bytes",
            sample.quota_nonpaged_pool_bytes as f64,
        )
        .set("page_fault_count", f64::from(sample.page_fault_count))
        .set("read_bytes", sample.read_bytes as f64)
        .set("write_bytes", sample.write_bytes as f64)
        .set("handle_count", f64::from(sample.handle_count))
        .set("gdi_objects", f64::from(sample.gdi_objects))
        .set("user_objects", f64::from(sample.user_objects));
    value
}

pub fn sample_current() -> Option<ProcessSample> {
    sample_process(unsafe { GetCurrentProcess() })
}

/// Lightweight CPU-time reader for the adaptive governor (avoids working-set walks).
pub fn current_cpu_100ns() -> u64 {
    let mut created = windows::Win32::Foundation::FILETIME::default();
    let mut exited = windows::Win32::Foundation::FILETIME::default();
    let mut kernel = windows::Win32::Foundation::FILETIME::default();
    let mut user = windows::Win32::Foundation::FILETIME::default();
    if unsafe {
        GetProcessTimes(
            GetCurrentProcess(),
            &mut created,
            &mut exited,
            &mut kernel,
            &mut user,
        )
    }
    .is_err()
    {
        return 0;
    }
    ticks(kernel) + ticks(user)
}

/// Hints Windows to trim clean pages when entering an idle/paused state.
pub fn trim_working_set() {
    unsafe {
        // EmptyWorkingSet only evicts resident pages; it cannot give
        // commit back. HeapCompact walks the process heap and returns
        // fully-free pages to the OS — that is what actually lowers
        // peak commit across domain restarts (measured ~+22 MB per
        // monitor-mode switch without it: freed pools sit in the
        // heap's free lists while fresh pools grow the high-water).
        if let Ok(heap) = GetProcessHeap() {
            let _ = HeapCompact(heap, HEAP_FLAGS(0));
        }
        let _ = EmptyWorkingSet(GetCurrentProcess());
    }
}

#[allow(dead_code)]
pub fn open_for_sample(pid: u32) -> Option<OwnedHandle> {
    let handle = hr(
        unsafe {
            windows::Win32::System::Threading::OpenProcess(
                windows::Win32::System::Threading::PROCESS_QUERY_LIMITED_INFORMATION,
                false,
                pid,
            )
        },
        "open process",
    )
    .ok()?;
    OwnedHandle::new(handle)
}

#[cfg(test)]
mod tests {
    use super::current_cpu_100ns;

    #[test]
    fn current_cpu_100ns_is_monotonic() {
        let a = current_cpu_100ns();
        let b = current_cpu_100ns();
        assert!(b >= a);
    }
}

/// Runs a program that may hang or fill the memory, such as one that reads a downloaded file.
/// Gives its exit status and what it wrote to stderr, or `TimedOut` when it had to be stopped.
pub fn run_limited(
    command: &mut std::process::Command,
    time: std::time::Duration,
    memory: usize,
) -> std::io::Result<(std::process::ExitStatus, String)> {
    use std::io::Read;
    use std::os::windows::{io::AsRawHandle, process::CommandExt};
    use windows::Win32::System::JobObjects::*;
    use windows::Win32::Foundation::WAIT_OBJECT_0;
    use windows::Win32::System::Threading::WaitForSingleObject;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_PROCESS_MEMORY
        | JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
        // A crash ends the program without a report window.
        | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION;
    limits.ProcessMemoryLimit = memory;
    let job = unsafe { CreateJobObjectW(None, windows::core::PCWSTR::null()) }?;
    let job = OwnedHandle::new(job).ok_or_else(std::io::Error::last_os_error)?;
    unsafe {
        SetInformationJobObject(
            job.get(),
            JobObjectExtendedLimitInformation,
            (&raw const limits).cast(),
            size_of_val(&limits) as u32,
        )
    }?;
    let mut child = command
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()?;
    let process = HANDLE(child.as_raw_handle());
    let assigned = unsafe { AssignProcessToJobObject(job.get(), process) };
    // Read while it runs: a program that writes a lot would otherwise wait for a reader.
    let stderr = child.stderr.take();
    let reader = std::thread::spawn(move || {
        let mut text = Vec::new();
        let _ = stderr.map(|mut stderr| stderr.read_to_end(&mut text));
        String::from_utf8_lossy(&text).into_owned()
    });
    let wait = u32::try_from(time.as_millis()).unwrap_or(u32::MAX - 1);
    let ended = unsafe { WaitForSingleObject(process, wait) } == WAIT_OBJECT_0;
    if !ended || assigned.is_err() {
        let _ = child.kill();
    }
    let status = child.wait()?;
    assigned?;
    if !ended {
        return Err(std::io::ErrorKind::TimedOut.into());
    }
    Ok((status, reader.join().unwrap_or_default()))
}

#[cfg(test)]
mod limited_tests {
    use super::*;
    use std::process::Command;
    use std::time::{Duration, Instant};

    #[test]
    fn a_limited_program_reports_back_or_is_stopped() {
        let run = |line: &str, time| {
            run_limited(Command::new("cmd").args(["/c", line]), Duration::from_millis(time), 1 << 28)
        };
        let (status, text) = run("echo wrong 1>&2 & exit 2", 20_000).unwrap();
        assert_eq!((status.code(), text.trim()), (Some(2), "wrong"));
        let start = Instant::now();
        let stopped = run("ping -n 30 127.0.0.1", 300).unwrap_err();
        assert_eq!(stopped.kind(), std::io::ErrorKind::TimedOut);
        assert!(start.elapsed() < Duration::from_secs(10));
    }
}
