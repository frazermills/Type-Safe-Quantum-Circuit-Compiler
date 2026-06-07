use crate::ir::{Circuit, Op, QubitId, RegisterId};
use std::collections::HashSet;

#[derive(Debug)]
pub enum VerifyError {
    QubitIndexOutOfBounds { id: QubitId, num_qubits: usize },
    ClassicalIndexOutOfBounds { id: RegisterId, num_cbits: usize },
    SelfControl { gate: &'static str, qubit: QubitId },
    UnreachableClassicalRef { id: RegisterId },
}

pub fn verify(circuit: &Circuit) -> Result<(), Vec<VerifyError>> {
    let mut errors = Vec::new();
    let mut measured_registers = HashSet::new();

    verify_ops(
        &circuit.ops,
        circuit.num_qubits,
        circuit.num_cbits,
        &mut measured_registers,
        &mut errors,
    );

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

fn verify_ops(
    ops: &[Op],
    num_qubits: usize,
    num_cbits: usize,
    measured_registers: &mut HashSet<usize>,
    errors: &mut Vec<VerifyError>,
) {
    for op in ops {
        match op {
            Op::H(q)
            | Op::X(q)
            | Op::Y(q)
            | Op::Z(q)
            | Op::S(q)
            | Op::T(q)
            | Op::Sdg(q)
            | Op::Tdg(q)
            | Op::SX(q)
            | Op::Reset(q)
            | Op::Rx(q, _)
            | Op::Ry(q, _)
            | Op::Rz(q, _)
            | Op::U3(q, _, _, _) => {
                check_q_bound(*q, num_qubits, errors);
            }

            Op::CX(c, t)
            | Op::CZ(c, t)
            | Op::CY(c, t)
            | Op::Swap(c, t)
            | Op::ISWap(c, t)
            | Op::ECR(c, t)
            | Op::CRz(c, t, _) => {
                check_q_bound(*c, num_qubits, errors);
                check_q_bound(*t, num_qubits, errors);
                if c == t {
                    errors.push(VerifyError::SelfControl {
                        gate: "2-qubit",
                        qubit: *c,
                    });
                }
            }

            Op::CCX(c1, c2, t) => {
                check_q_bound(*c1, num_qubits, errors);
                check_q_bound(*c2, num_qubits, errors);
                check_q_bound(*t, num_qubits, errors);
                if c1 == c2 || c1 == t || c2 == t {
                    errors.push(VerifyError::SelfControl {
                        gate: "CCX",
                        qubit: *t,
                    });
                }
            }

            Op::Measure { qubit, cbit } => {
                check_q_bound(*qubit, num_qubits, errors);
                check_c_bound(*cbit, num_cbits, errors);
                measured_registers.insert(cbit.0);
            }

            Op::Barrier(qubits) => {
                for q in qubits {
                    check_q_bound(*q, num_qubits, errors);
                }
            }

            Op::If {
                condition,
                then_body,
                else_body,
                ..
            } => {
                check_c_bound(*condition, num_cbits, errors);

                if !measured_registers.contains(&condition.0) {
                    errors.push(VerifyError::UnreachableClassicalRef { id: *condition });
                }

                verify_ops(then_body, num_qubits, num_cbits, measured_registers, errors);
                verify_ops(else_body, num_qubits, num_cbits, measured_registers, errors);
            }
            _ => {} // other classical ops ignored
        }
    }
}

fn check_q_bound(q: QubitId, max: usize, errors: &mut Vec<VerifyError>) {
    if q >= max {
        errors.push(VerifyError::QubitIndexOutOfBounds {
            id: q,
            num_qubits: max,
        });
    }
}

fn check_c_bound(c: RegisterId, max: usize, errors: &mut Vec<VerifyError>) {
    if c.0 >= max {
        errors.push(VerifyError::ClassicalIndexOutOfBounds {
            id: c,
            num_cbits: max,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::lower;
    use crate::qio::{apply_u, meas_qbit, mk_qbit, q_return};
    use crate::unitary::Unitary;

    #[test]
    fn test_valid_bell_circuit_passes() {
        let prog = mk_qbit(false).bind(|q0| {
            mk_qbit(false).bind(move |q1| {
                apply_u(Unitary::h(&q0).then(Unitary::cx(&q0, &q1)))
                    .then(meas_qbit(q0).bind(move |(_m, _measured)| q_return(())))
            })
        });
        assert!(verify(&lower(prog)).is_ok());
    }

    #[test]
    fn test_self_control_detected() {
        // only reachable by injecting bad ops directly as the QIO API prevents this
        let mut c = Circuit::new();
        c.num_qubits = 1;
        c.ops.push(Op::CX(0, 0));
        let result = verify(&c);
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err()[0],
            VerifyError::SelfControl { .. }
        ));
    }

    #[test]
    fn test_unreachable_classical_ref_detected() {
        let mut c = Circuit::new();
        c.num_qubits = 1;
        c.num_cbits = 1;
        c.ops.push(Op::If {
            condition: RegisterId(0),
            expected: 1,
            mask: None,
            then_body: vec![],
            else_body: vec![],
        });
        let result = verify(&c);
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err()[0],
            VerifyError::UnreachableClassicalRef { .. }
        ));
    }
}
