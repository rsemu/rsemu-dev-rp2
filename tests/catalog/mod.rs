//! The catalog these tests build their boards from: this crate's family, and
//! the families the tests' own machine descriptions name on top of a board
//! -- the Cortex-M33 and Hazard3 cores a hand-built machine instantiates, the
//! serial NOR flash beside them, and the AT24C EEPROM the I2C tests hang on a
//! bus. Each test binary includes the module and uses what it needs.

#![allow(dead_code)]

use rsemu_core::machine::{Bindings, BuildOptions, Catalog, CatalogEntry, ClassTable, Machine};
use rsemu_core::{Registry, Result};

/// Every family the tests here need, registered into one catalog.
pub(crate) fn compose() -> Result<Catalog> {
    let mut c = Catalog::new();
    rsemu_dev_rp2::register(&mut c)?;
    rsemu_cpu_arm::register(&mut c)?;
    #[cfg(feature = "rsemu-cpu-riscv")]
    rsemu_cpu_riscv::register(&mut c)?;
    #[cfg(feature = "rsemu-dev-storage")]
    rsemu_dev_storage::register(&mut c)?;
    rsemu_dev_secure::register(&mut c)?;
    Ok(c)
}

/// The board called `name`, if this build has it.
pub(crate) fn machine(name: &str) -> Option<&'static CatalogEntry> {
    compose().ok()?.machine(name)
}

/// Every device class the catalog can construct.
pub(crate) fn registry() -> Result<Registry> {
    Ok(compose()?.registry().clone())
}

/// The catalog's machine-graph bindings.
pub(crate) fn bindings() -> Result<Bindings> {
    Ok(compose()?.bindings().clone())
}

/// What the validator checks a machine file against.
pub(crate) fn classes() -> ClassTable {
    compose().expect("the families compose").classes().clone()
}

/// [`BuildOptions`] wired to the catalog.
pub(crate) fn build_options() -> Result<BuildOptions> {
    Ok(compose()?.build_options())
}

/// Build the board called `name` with `media` in its slots.
pub(crate) fn build_catalog(name: &str, media: &[(&str, &[u8])]) -> Result<Machine> {
    compose()?.build(name, media).map(|(machine, _)| machine)
}
