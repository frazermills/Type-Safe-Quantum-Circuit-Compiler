use std::{
    fs::File,
    io::{BufWriter, Write},
};

pub enum Op {
    H(usize),
    CX(usize, usize), // (control, target)
    Measure(usize, usize), // (qbit index, classical bit index)
}

pub struct Circuit {
    pub num_qubits: usize,
    pub num_cbits: usize,
    pub ops: Vec<Op>,
}

impl Circuit {
    pub fn new(num_qubits: usize, num_cbits: usize) -> Self {
        Self {
            num_qubits,
            num_cbits,
            ops: Vec::new(),
        }
    }

    pub fn h(&mut self, target: usize) {
        self.ops.push(Op::H(target));
    }

    pub fn cx(&mut self, control: usize, target: usize) {
        self.ops.push(Op::CX(control, target));
    }

    pub fn measure(&mut self, qubit: usize, cbit: usize) {
        self.ops.push(Op::Measure(qubit, cbit));
    }

    pub fn to_qasm(&self) -> String {
        let mut qasm = String::from("OPENQASM 3.0;\ninclude \"stdgates.inc\";\n\n");
        
        qasm.push_str(&format!("qubit[{}] q;\n", self.num_qubits));
        qasm.push_str(&format!("bit[{}] c;\n\n", self.num_cbits));

        for op in &self.ops {
            match op {
                Op::H(q) => qasm.push_str(&format!("h q[{}];\n", q)),
                Op::CX(ctrl, tgt) => qasm.push_str(&format!("cx q[{}], q[{}];\n", ctrl, tgt)),
                Op::Measure(q, c) => qasm.push_str(&format!("c[{}] = measure q[{}];\n", c, q)),
            }
        }
        qasm
    }
}

fn main() {
    // allocate 2 qbits and 2 classical bits
    let mut circuit = Circuit::new(2, 2);

    // entanglement
    circuit.h(0);
    circuit.cx(0, 1);

    circuit.measure(0, 0);
    circuit.measure(1, 1);

    let qasm_output = circuit.to_qasm();

    let file = File::create("output.qasm")
        .expect("error creating file");
    let mut writer = BufWriter::new(&file);

    write!(&mut writer, "{}", qasm_output)
        .expect("error writing file");

    println!("output in output.qasm");
}
