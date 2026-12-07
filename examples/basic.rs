use std::io::Error;

use err_flow::ResultExt;

fn main() -> Result<(), Error> {
    let readme = std::fs::read_to_string("README.mdf").debug_panic()?;

    println!("README:\n{readme}");

    Ok(())
}
