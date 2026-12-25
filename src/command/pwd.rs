use crate::ShellError;

pub fn run_pwd() -> Result<(), ShellError> {
    let path = std::env::current_dir()?;
    println!("{}", path.display());
    Ok(())
}
