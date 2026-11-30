#![allow(unused, reason = "wip, unused expected")]
// mod slint_modules;

use slint::{ComponentHandle, Global};

pub mod slint_modules {
    // slint::include_modules!();
}

const INIT_FAILURE_MESSAGE: &str = "Failed to initialize library anchor in crate 'native-theme-slint'";

pub fn init_library<'a, C: ComponentHandle>(component: &'a C) -> Result<(), ()>
// where
//     Library<'a>: Global<'a, C>,
{
    Ok(())
}
