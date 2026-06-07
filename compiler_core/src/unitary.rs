use crate::ir::{AngleExpr, QubitId};
use crate::qubit::{Qubit, Superposition};

#[derive(Clone, Debug)]
pub enum GateOp {
    // Single-qubit gates
    H(QubitId),
    X(QubitId),
    Y(QubitId),
    Z(QubitId),
    S(QubitId),
    T(QubitId),
    Sdg(QubitId),
    Tdg(QubitId),
    SX(QubitId),

    // Parametric single-qubit
    Rx(QubitId, AngleExpr),
    Ry(QubitId, AngleExpr),
    Rz(QubitId, AngleExpr),
    U3(QubitId, AngleExpr, AngleExpr, AngleExpr),

    // Two-qubit gates
    CX(QubitId, QubitId),
    CZ(QubitId, QubitId),
    CY(QubitId, QubitId),
    Swap(QubitId, QubitId),
    ISWap(QubitId, QubitId),
    ECR(QubitId, QubitId),
    CRz(QubitId, QubitId, AngleExpr),

    // Three-qubit gates
    CCX(QubitId, QubitId, QubitId),
}

#[derive(Clone, Debug, Default)]
pub struct Unitary {
    pub(crate) ops: Vec<GateOp>,
}

impl Unitary {
    pub fn identity() -> Self {
        Self { ops: vec![] }
    }

    pub fn then(mut self, other: Unitary) -> Self {
        self.ops.extend(other.ops);
        self
    }

    pub fn h(q: &Qubit<Superposition>) -> Self {
        Self {
            ops: vec![GateOp::H(q.id)],
        }
    }
    pub fn x(q: &Qubit<Superposition>) -> Self {
        Self {
            ops: vec![GateOp::X(q.id)],
        }
    }
    pub fn y(q: &Qubit<Superposition>) -> Self {
        Self {
            ops: vec![GateOp::Y(q.id)],
        }
    }
    pub fn z(q: &Qubit<Superposition>) -> Self {
        Self {
            ops: vec![GateOp::Z(q.id)],
        }
    }
    pub fn s(q: &Qubit<Superposition>) -> Self {
        Self {
            ops: vec![GateOp::S(q.id)],
        }
    }
    pub fn t(q: &Qubit<Superposition>) -> Self {
        Self {
            ops: vec![GateOp::T(q.id)],
        }
    }
    pub fn sdg(q: &Qubit<Superposition>) -> Self {
        Self {
            ops: vec![GateOp::Sdg(q.id)],
        }
    }
    pub fn tdg(q: &Qubit<Superposition>) -> Self {
        Self {
            ops: vec![GateOp::Tdg(q.id)],
        }
    }
    pub fn sx(q: &Qubit<Superposition>) -> Self {
        Self {
            ops: vec![GateOp::SX(q.id)],
        }
    }

    pub fn rx(q: &Qubit<Superposition>, theta: AngleExpr) -> Self {
        Self {
            ops: vec![GateOp::Rx(q.id, theta)],
        }
    }

    pub fn ry(q: &Qubit<Superposition>, theta: AngleExpr) -> Self {
        Self {
            ops: vec![GateOp::Ry(q.id, theta)],
        }
    }

    pub fn rz(q: &Qubit<Superposition>, theta: AngleExpr) -> Self {
        Self {
            ops: vec![GateOp::Rz(q.id, theta)],
        }
    }

    pub fn u3(
        q: &Qubit<Superposition>,
        theta: AngleExpr,
        phi: AngleExpr,
        lambda: AngleExpr,
    ) -> Self {
        Self {
            ops: vec![GateOp::U3(q.id, theta, phi, lambda)],
        }
    }

    pub fn cx(control: &Qubit<Superposition>, target: &Qubit<Superposition>) -> Self {
        Self {
            ops: vec![GateOp::CX(control.id, target.id)],
        }
    }

    pub fn cz(control: &Qubit<Superposition>, target: &Qubit<Superposition>) -> Self {
        Self {
            ops: vec![GateOp::CZ(control.id, target.id)],
        }
    }

    pub fn cy(control: &Qubit<Superposition>, target: &Qubit<Superposition>) -> Self {
        Self {
            ops: vec![GateOp::CY(control.id, target.id)],
        }
    }

    pub fn swap(a: &Qubit<Superposition>, b: &Qubit<Superposition>) -> Self {
        Self {
            ops: vec![GateOp::Swap(a.id, b.id)],
        }
    }

    pub fn iswap(a: &Qubit<Superposition>, b: &Qubit<Superposition>) -> Self {
        Self {
            ops: vec![GateOp::ISWap(a.id, b.id)],
        }
    }

    pub fn ecr(a: &Qubit<Superposition>, b: &Qubit<Superposition>) -> Self {
        Self {
            ops: vec![GateOp::ECR(a.id, b.id)],
        }
    }

    pub fn crz(
        control: &Qubit<Superposition>,
        target: &Qubit<Superposition>,
        theta: AngleExpr,
    ) -> Self {
        Self {
            ops: vec![GateOp::CRz(control.id, target.id, theta)],
        }
    }

    pub fn ccx(
        control1: &Qubit<Superposition>,
        control2: &Qubit<Superposition>,
        target: &Qubit<Superposition>,
    ) -> Self {
        Self {
            ops: vec![GateOp::CCX(control1.id, control2.id, target.id)],
        }
    }
}
