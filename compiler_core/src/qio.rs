use crate::qubit::{Measured, Qubit, Superposition};
use crate::unitary::Unitary;
use std::marker::PhantomData;
use std::sync::Arc;

#[derive(Clone)]
pub enum QIO<A> {
    Return(A),
    MkQbit {
        init: bool,
        cont: Arc<dyn Fn(Qubit<Superposition>) -> QIO<A>>,
    },
    ApplyU {
        gate: Unitary,
        cont: Box<QIO<A>>,
    },
    MeasQbit {
        qubit: Qubit<Superposition>,
        cont: Arc<dyn Fn(bool) -> QIO<A>>,
    },
}

impl<A: 'static> QIO<A> {
    pub fn bind<B: 'static>(self, f: impl Fn(A) -> QIO<B> + 'static) -> QIO<B> {
        bind_impl(self, Arc::new(f))
    }

    pub fn then<B: Clone + 'static>(self, next: QIO<B>) -> QIO<B> {
        self.bind(move |_| next.clone())
    }
}

type SharedFn<A, B> = Arc<dyn Fn(A) -> QIO<B>>;

fn bind_impl<A: 'static, B: 'static>(qio: QIO<A>, f: SharedFn<A, B>) -> QIO<B> {
    match qio {
        QIO::Return(val) => f(val),

        QIO::MkQbit { init, cont } => QIO::MkQbit {
            init,
            cont: Arc::new(move |q| bind_impl(cont(q), f.clone())),
        },

        QIO::ApplyU { gate, cont } => QIO::ApplyU {
            gate,
            cont: Box::new(bind_impl(*cont, f)),
        },

        QIO::MeasQbit { qubit, cont } => QIO::MeasQbit {
            qubit,
            cont: Arc::new(move |b| bind_impl(cont(b), f.clone())),
        },
    }
}

pub fn q_return<A>(val: A) -> QIO<A> {
    QIO::Return(val)
}

pub fn mk_qbit(init: bool) -> QIO<Qubit<Superposition>> {
    QIO::MkQbit {
        init,
        cont: Arc::new(|q| QIO::Return(q)),
    }
}

pub fn apply_u(gate: Unitary) -> QIO<()> {
    QIO::ApplyU {
        gate,
        cont: Box::new(QIO::Return(())),
    }
}

pub fn meas_qbit(qubit: Qubit<Superposition>) -> QIO<(bool, Qubit<Measured>)> {
    let id = qubit.id;
    QIO::MeasQbit {
        qubit,
        cont: Arc::new(move |b| {
            QIO::Return((
                b,
                Qubit::<Measured> {
                    id,
                    _marker: PhantomData,
                },
            ))
        }),
    }
}

pub trait Qdata: Sized + Clone {
    type Classical: Clone;
    fn mk_q(val: Self::Classical) -> QIO<Self>;
    fn meas_q(self) -> QIO<Self::Classical>;
}

impl Qdata for Qubit<Superposition> {
    type Classical = bool;
    fn mk_q(b: bool) -> QIO<Self> {
        mk_qbit(b)
    }
    fn meas_q(self) -> QIO<Self::Classical> {
        meas_qbit(self).bind(|(b, _measured)| q_return(b))
    }
}

impl<A: Qdata + 'static, B: Qdata + 'static> Qdata for (A, B)
where
    A::Classical: 'static,
    B::Classical: 'static,
{
    type Classical = (A::Classical, B::Classical);

    fn mk_q((a, b): Self::Classical) -> QIO<Self> {
        A::mk_q(a).bind(move |qa| {
            // clone the variables so the `Fn` closure can be called multiple times
            let qa_captured = qa.clone();
            B::mk_q(b.clone()).bind(move |qb| q_return((qa_captured.clone(), qb)))
        })
    }

    fn meas_q(self) -> QIO<Self::Classical> {
        let (qa, qb) = self;
        qa.meas_q().bind(move |a| {
            let a_captured = a.clone();
            qb.clone()
                .meas_q()
                .bind(move |b| q_return((a_captured.clone(), b)))
        })
    }
}
