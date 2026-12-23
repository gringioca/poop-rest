use std::{env, fs, io, path::PathBuf};

pub fn write(name: &str, content: &str) -> io::Result<()> {
    let target = env::var_os("CARGO_TARGET_DIR").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../target"),
        PathBuf::from,
    );
    let directory = target.join("poopgen");
    fs::create_dir_all(&directory).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("creating {}: {error}", directory.display()),
        )
    })?;
    let path = directory.join(name);
    fs::write(&path, content).map_err(|error| {
        io::Error::new(error.kind(), format!("writing {}: {error}", path.display()))
    })?;
    println!("{}", path.canonicalize()?.display());
    Ok(())
}
