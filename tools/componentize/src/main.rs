use std::{env, error::Error, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let input = args.next().ok_or("missing core Wasm path")?;
    let output = args.next().ok_or("missing component path")?;
    if args.next().is_some() {
        return Err("usage: componentize INPUT.wasm OUTPUT.wasm".into());
    }
    let module = fs::read(input)?;
    let component = wit_component::ComponentEncoder::default()
        .module(&module)?
        .validate(true)
        .encode()?;
    fs::write(output, component)?;
    Ok(())
}
