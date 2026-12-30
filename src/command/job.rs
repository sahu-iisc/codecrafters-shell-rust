use crate::{ShellError, ShellInput, redirect_to_stand_output};
use once_cell::sync::Lazy;
use std::cell::{RefCell, RefMut};
use std::fmt::Write as _;
use std::io::{self, Write as _};
use std::process::{Child, Command, Stdio};

thread_local! {
    pub static CONFIG: Lazy<RefCell<Vec<BackgroundExecutable>>> = Lazy::new(|| {
        let data = Vec::new();
        RefCell::new(data)
    });

    pub static INDEX: Lazy<RefCell<u32>> = Lazy::new(|| {
        let data = 0;
        RefCell::new(data)
    });
}

pub fn check_background_jobs_status() {
    let mut output = String::new();
    CONFIG.with(|config| {
        let mut jobs = config.borrow_mut();
        check_finish_job(&mut jobs);
        display_jobs(&mut output, &mut jobs, false);
        if jobs.is_empty() {
            INDEX.with(|index| *index.borrow_mut() = 0);
        }
    });
    if !output.is_empty() {
        redirect_to_stand_output(&output, &None).expect("Something Went Wrong");
        let _ = io::stdout().flush();
    }
}

pub fn run_jobs(input: &mut ShellInput) -> Result<(), ShellError> {
    let mut output = String::new();

    CONFIG.with(|config| {
        let mut jobs = config.borrow_mut();

        check_finish_job(&mut jobs);
        display_jobs(&mut output, &mut jobs, true);
        if jobs.is_empty() {
            INDEX.with(|index| *index.borrow_mut() = 0);
        }
    });

    redirect_to_stand_output(&output, &input.standard_output_file)?;
    if input.standard_err_file.is_some() {
        redirect_to_stand_output("", &input.standard_err_file)?;
    }

    Ok(())
}

fn display_jobs(output: &mut String, jobs: &mut RefMut<Vec<BackgroundExecutable>>, allow_running_job: bool) {
    let len = jobs.len();
    for (idx, job) in jobs.iter().enumerate() {
        let marker = if idx + 1 == len {
            '+'
        } else if idx + 2 == len {
            '-'
        } else {
            ' '
        };

        let (status, cmd) = match job.status {
            JobStatus::Running => ("Running", format!("{} &", job.command_line)),
            JobStatus::Finished => ("Done", job.command_line.clone()),
        };

        if status == "Running" && !allow_running_job {
            continue;
        }

        if allow_running_job {
            let _ = writeln!(output, "[{}]{}  {:<24}{}", job.job_index, marker, status, cmd);
        } else {
            let _ = writeln!(output, "[{}]{}  {:<21}{}", job.job_index, marker, status, cmd);
        }
    }

    jobs.retain(|job| matches!(job.status, JobStatus::Running));
}

fn check_finish_job(jobs: &mut RefMut<Vec<BackgroundExecutable>>) {
    for job in jobs.iter_mut() {
        if matches!(job.status, JobStatus::Running)
            && matches!(job.child.try_wait(), Ok(Some(_)))
        {
            job.status = JobStatus::Finished;
        }
    }
}

#[derive(Debug)]
struct BackgroundExecutable {
    job_index: u32,
    job_id: u32,
    child: Child,
    status: JobStatus,
    command_line: String,
}
#[derive(Debug, Clone, PartialEq, PartialOrd)]

enum JobStatus {
    Running,
    Finished,
}

pub fn run_background_executable(shell_input: &mut ShellInput) -> Result<(), ShellError> {
    let mut args: Vec<&str> = shell_input
        .args
        .iter()
        .map(String::as_str)
        .filter(|arg| !arg.trim().is_empty())
        .collect();
    if args.last() == Some(&"&") {
        args.pop();
    }

    let child = Command::new(shell_input.command.as_str())
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::inherit())
        .stderr(Stdio::null())
        .spawn()?;

    let command_line = if args.is_empty() {
        shell_input.command.as_str().to_string()
    } else {
        format!("{} {}", shell_input.command.as_str(), args.join(" "))
    };

    let job_index = CONFIG.with(|config| {
        let next = config
            .borrow()
            .iter()
            .map(|j| j.job_index)
            .max()
            .unwrap_or(0)
            + 1;
        INDEX.with(|index| *index.borrow_mut() = next);
        next
    });

    let job = BackgroundExecutable {
        job_index,
        job_id: child.id(),
        child,
        status: JobStatus::Running,
        command_line,
    };

    println!("[{}] {}", job.job_index, job.job_id);

    CONFIG.with(|config| {
        config.borrow_mut().push(job);
    });

    Ok(())
}