use crate::registrar::Registrar;

pub trait Mod {
    fn namespace(&self) -> &'static str;
    fn register(&self, r: &mut Registrar);
}
