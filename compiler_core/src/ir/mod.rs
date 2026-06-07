pub mod circuit;
pub mod lower;
pub mod verify;

pub use circuit::Circuit;
pub use lower::lower;
pub use verify::verify;

pub type QubitId = usize;

#[derive(Debug, Clone, PartialEq)]
pub enum AngleExpr {
    Constant(f64),
    Symbol(String),
    Neg(Box<AngleExpr>),
    Add(Box<AngleExpr>, Box<AngleExpr>),
    Mul(Box<AngleExpr>, f64),
}

#[derive(Debug, Clone, PartialEq)]
pub enum ClassicalOp {
    And,
    Or,
    Xor,
    Not,
    Add,
    Sub,
    Mul,
    ShiftLeft(u8),
    ShiftRight(u8),
    Eq,
    Ne,
    Lt,
    Gt,
    Le,
    Ge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RegisterId(pub usize);

#[derive(Debug, Clone, Copy)]
pub struct DeferredBit {
    pub id: RegisterId,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Op {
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

    // Three-qubit
    CCX(QubitId, QubitId, QubitId),

    // Classical control & Measurement
    Measure {
        qubit: QubitId,
        cbit: RegisterId,
    },
    Reset(QubitId),
    Barrier(Vec<QubitId>),

    // Classical computation (QPU-side)
    Classical {
        op: ClassicalOp,
        inputs: Vec<RegisterId>,
        output: RegisterId,
    },

    // Control flow
    If {
        condition: RegisterId,
        expected: u64,
        mask: Option<u64>,
        then_body: Vec<Op>,
        else_body: Vec<Op>,
    },
    While {
        condition: RegisterId,
        max_iter: Option<u32>,
        body: Vec<Op>,
    },
}

#[derive(Debug, Clone)]
pub struct GateDef {
    pub name: String,
    pub qubits: Vec<QubitId>,
    pub body: Vec<Op>,
}
