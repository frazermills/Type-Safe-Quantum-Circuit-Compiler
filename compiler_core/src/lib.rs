pub mod backend;
pub mod ir;
pub mod qio;
pub mod qubit;
pub mod unitary;

#[macro_export]
macro_rules! apply {
    ($($gate:ident($($arg:expr),*);)*) => {
        $crate::qio::apply_u(
            $crate::unitary::Unitary::identity()
            $(.then($crate::unitary::Unitary::$gate($($arg),*)))*
        )
    };
}
