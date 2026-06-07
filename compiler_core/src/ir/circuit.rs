use crate::ir::{GateDef, Op, RegisterId};

#[derive(Debug)]
pub struct Circuit {
    pub num_qubits: usize,
    pub num_cbits: usize,
    pub ops: Vec<Op>,
    pub gate_defs: Vec<GateDef>,
    pub next_qubit_id: usize,
    pub next_cbit_id: usize,
}

impl Default for Circuit {
    fn default() -> Self {
        Self::new()
    }
}

impl Circuit {
    pub fn new() -> Self {
        Self {
            num_qubits: 0,
            num_cbits: 0,
            ops: Vec::new(),
            gate_defs: Vec::new(),
            next_qubit_id: 0,
            next_cbit_id: 0,
        }
    }

    pub(crate) fn alloc_qubit_id(&mut self) -> usize {
        let id = self.next_qubit_id;
        self.next_qubit_id += 1;
        self.num_qubits += 1;
        id
    }

    pub(crate) fn alloc_cbit_id(&mut self) -> RegisterId {
        let id = RegisterId(self.next_cbit_id);
        self.next_cbit_id += 1;
        self.num_cbits += 1;
        id
    }

    pub(crate) fn push_op(&mut self, op: Op) {
        self.ops.push(op);
    }

    pub(crate) fn new_child_of(parent: &Circuit) -> Self {
        Self {
            num_qubits: parent.num_qubits,
            num_cbits: parent.num_cbits,
            ops: Vec::new(),
            gate_defs: Vec::new(),
            next_qubit_id: parent.next_qubit_id,
            next_cbit_id: parent.next_cbit_id,
        }
    }
}
