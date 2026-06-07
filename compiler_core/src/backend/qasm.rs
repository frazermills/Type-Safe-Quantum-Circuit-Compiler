use crate::ir::{AngleExpr, Circuit, Op};
use std::fmt::Write;

pub fn emit(c: &Circuit) -> String {
    let mut qasm = String::from("OPENQASM 3.0;\ninclude \"stdgates.inc\";\n\n");

    _ = write!(&mut qasm, "qubit[{}] q;\n", c.num_qubits);
    _ = write!(&mut qasm, "bit[{}] c;\n\n", c.num_cbits);

    qasm.push_str(&emit_block(&c.ops, 0));
    qasm
}

fn emit_angle(expr: &AngleExpr) -> String {
    match expr {
        AngleExpr::Constant(f) => f.to_string(),
        AngleExpr::Symbol(s) => s.clone(),
        AngleExpr::Neg(inner) => format!("-({})", emit_angle(inner)),
        AngleExpr::Add(a, b) => format!("({}) + ({})", emit_angle(a), emit_angle(b)),
        AngleExpr::Mul(a, f) => format!("({}) * {}", emit_angle(a), f),
    }
}

fn emit_block(ops: &[Op], indent_level: usize) -> String {
    let mut out = String::new();
    let indent = "    ".repeat(indent_level);

    for op in ops {
        match op {
            Op::H(q) => out.push_str(&format!("{}h q[{}];\n", indent, q)),
            Op::X(q) => out.push_str(&format!("{}x q[{}];\n", indent, q)),
            Op::Y(q) => out.push_str(&format!("{}y q[{}];\n", indent, q)),
            Op::Z(q) => out.push_str(&format!("{}z q[{}];\n", indent, q)),
            Op::S(q) => out.push_str(&format!("{}s q[{}];\n", indent, q)),
            Op::T(q) => out.push_str(&format!("{}t q[{}];\n", indent, q)),
            Op::Sdg(q) => out.push_str(&format!("{}sdg q[{}];\n", indent, q)),
            Op::Tdg(q) => out.push_str(&format!("{}tdg q[{}];\n", indent, q)),
            Op::SX(q) => out.push_str(&format!("{}sx q[{}];\n", indent, q)),
            Op::Rx(q, angle) => {
                out.push_str(&format!("{}rx({}) q[{}];\n", indent, emit_angle(angle), q))
            }
            Op::Ry(q, angle) => {
                out.push_str(&format!("{}ry({}) q[{}];\n", indent, emit_angle(angle), q))
            }
            Op::Rz(q, angle) => {
                out.push_str(&format!("{}rz({}) q[{}];\n", indent, emit_angle(angle), q))
            }
            Op::U3(q, theta, phi, lambda) => out.push_str(&format!(
                "{}U({}, {}, {}) q[{}];\n",
                indent,
                emit_angle(theta),
                emit_angle(phi),
                emit_angle(lambda),
                q
            )),

            Op::CX(a, b) => out.push_str(&format!("{}cx q[{}], q[{}];\n", indent, a, b)),
            Op::CZ(a, b) => out.push_str(&format!("{}cz q[{}], q[{}];\n", indent, a, b)),
            Op::CY(a, b) => out.push_str(&format!("{}cy q[{}], q[{}];\n", indent, a, b)),
            Op::Swap(a, b) => out.push_str(&format!("{}swap q[{}], q[{}];\n", indent, a, b)),

            Op::Measure { qubit, cbit } => {
                out.push_str(&format!(
                    "{}c[{}] = measure q[{}];\n",
                    indent, cbit.0, qubit
                ));
            }

            Op::If {
                condition,
                expected,
                then_body,
                else_body,
                ..
            } => {
                let expected_bool = if *expected == 1 { "true" } else { "false" };

                out.push_str(&format!(
                    "{}if (c[{}] == {}) {{\n",
                    indent, condition.0, expected_bool
                ));

                out.push_str(&emit_block(then_body, indent_level + 1));
                out.push_str(&format!("{}}}\n", indent));
                if !else_body.is_empty() {
                    out.push_str(&format!("{}else {{\n", indent));
                    out.push_str(&emit_block(else_body, indent_level + 1));
                    out.push_str(&format!("{}}}\n", indent));
                }
            }

            Op::Barrier(qubits) => {
                let q_strs: Vec<String> = qubits.iter().map(|q| format!("q[{}]", q)).collect();
                out.push_str(&format!("{}barrier {};\n", indent, q_strs.join(", ")));
            }

            Op::Reset(q) => out.push_str(&format!("{}reset q[{}];\n", indent, q)),
            _ => {}
        }
    }
    out
}
