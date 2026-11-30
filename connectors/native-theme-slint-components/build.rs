//! Uses [`native_theme_slint`] to generate slint source with the relevant types,
//! populated by this crate's `library_init` function

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _config = slint_build::CompilerConfiguration::new()
        .as_library("SystemTheme")
        .rust_module("slint_modules")
        ;

    // slint_build::compile_with_config("ui/system-components.slint", config)?;

    Ok(())
}
