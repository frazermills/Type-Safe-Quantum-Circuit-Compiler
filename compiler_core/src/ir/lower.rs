use crate::ir::{Circuit, Op};
use crate::qio::QIO;
use crate::qubit::{Qubit, Superposition};
use crate::unitary::GateOp;
use std::marker::PhantomData;

pub fn lower(qio: QIO<()>) -> Circuit {
    let mut builder = Circuit::new();
    lower_into(qio, &mut builder);
    builder
}

fn split_shared_suffix(
    mut then_ops: Vec<Op>,
    mut else_ops: Vec<Op>,
) -> (Vec<Op>, Vec<Op>, Vec<Op>) {
    let mut shared = Vec::new();

    loop {
        match (then_ops.last(), else_ops.last()) {
            (Some(a), Some(b)) if a == b => {
                shared.push(then_ops.pop().unwrap());
                else_ops.pop();
            }
            _ => break,
        }
    }

    shared.reverse(); // because it was built backwards above
    (then_ops, else_ops, shared)
}

fn lower_into(qio: QIO<()>, b: &mut Circuit) {
    match qio {
        QIO::Return(_) => {}

        QIO::MkQbit { cont, .. } => {
            let id = b.alloc_qubit_id();
            let qubit = Qubit {
                id,
                _marker: PhantomData::<Superposition>,
            };
            lower_into(cont(qubit), b)
        }

        QIO::ApplyU { gate, cont } => {
            for op in gate.ops {
                b.push_op(match op {
                    GateOp::H(q) => Op::H(q),
                    GateOp::X(q) => Op::X(q),
                    GateOp::Y(q) => Op::Y(q),
                    GateOp::Z(q) => Op::Z(q),
                    GateOp::S(q) => Op::S(q),
                    GateOp::T(q) => Op::T(q),
                    GateOp::Sdg(q) => Op::Sdg(q),
                    GateOp::Tdg(q) => Op::Tdg(q),
                    GateOp::SX(q) => Op::SX(q),
                    GateOp::Rx(q, a) => Op::Rx(q, a),
                    GateOp::Ry(q, a) => Op::Ry(q, a),
                    GateOp::Rz(q, a) => Op::Rz(q, a),
                    GateOp::U3(q, a, c, d) => Op::U3(q, a, c, d),
                    GateOp::CX(c, t) => Op::CX(c, t),
                    GateOp::CZ(c, t) => Op::CZ(c, t),
                    GateOp::CY(c, t) => Op::CY(c, t),
                    GateOp::Swap(a, c) => Op::Swap(a, c),
                    GateOp::ISWap(a, c) => Op::ISWap(a, c),
                    GateOp::ECR(a, c) => Op::ECR(a, c),
                    GateOp::CRz(c, t, a) => Op::CRz(c, t, a),
                    GateOp::CCX(c1, c2, t) => Op::CCX(c1, c2, t),
                });
            }
            lower_into(*cont, b)
        }

        QIO::MeasQbit { qubit, cont } => {
            let cbit = b.alloc_cbit_id();
            b.push_op(Op::Measure {
                qubit: qubit.id,
                cbit,
            });

            let then_qio = cont(true);
            let else_qio = cont(false);
            let mut then_circ = Circuit::new_child_of(b);
            let mut else_circ = Circuit::new_child_of(b);

            lower_into(then_qio, &mut then_circ);
            lower_into(else_qio, &mut else_circ);

            let (then_body, else_body, shared) = split_shared_suffix(then_circ.ops, else_circ.ops);

            b.num_qubits = then_circ.num_qubits.max(else_circ.num_qubits);
            b.num_cbits = then_circ.num_cbits.max(else_circ.num_cbits);
            b.next_qubit_id = then_circ.next_qubit_id.max(else_circ.next_qubit_id);
            b.next_cbit_id = then_circ.next_cbit_id.max(else_circ.next_cbit_id);

            b.push_op(Op::If {
                condition: cbit,
                expected: 1,
                mask: None,
                then_body,
                else_body,
            });

            for op in shared {
                b.push_op(op);
            }
        }
    }
}
