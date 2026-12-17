use super::*;

/// Every name in the shipped data files exists, world gen configs included.
#[test]
fn base_mod_links() {
    let mut r = Registrar::new();
    Nortech.register(&mut r);

    if let Err(errs) = r.link() {
        panic!("{errs:?}");
    }
}
