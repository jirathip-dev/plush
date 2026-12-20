use naga::valid::{Capabilities, ValidationFlags, Validator};
use plush_wgsl::{FLEECE_WGSL, shader};
use plushspec::Plush;
use std::{env, error::Error, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let path = env::args_os().nth(1).ok_or("pass a .plush.json path")?;
    let plush = Plush::read(&fs::read_to_string(path)?)?;
    let mut source = shader(&plush).wgsl;
    source.push_str(FLEECE_WGSL);
    let module = naga::front::wgsl::parse_str(&source).map_err(|e| e.emit_to_string(&source))?;
    Validator::new(ValidationFlags::all(), Capabilities::all())
        .validate(&module)
        .map_err(|e| e.emit_to_string(&source))?;
    Ok(())
}
