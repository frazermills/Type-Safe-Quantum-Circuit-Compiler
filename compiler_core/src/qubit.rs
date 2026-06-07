use crate::ir::QubitId;
use std::marker::PhantomData;

#[derive(Clone, Copy)]
pub struct Superposition;

#[derive(Clone, Copy)]
pub struct Measured;

#[derive(Debug, Clone, Copy)]
pub struct Qubit<State = Superposition> {
    pub(crate) id: QubitId,
    pub(crate) _marker: PhantomData<State>,
}
