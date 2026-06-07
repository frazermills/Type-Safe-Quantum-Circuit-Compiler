use compiler_core::qio::{apply_u, meas_qbit, mk_qbit, q_return};
use compiler_core::unitary::Unitary;

fn main() {
    let _prog = mk_qbit(false).bind(|q| {
        meas_qbit(q)
            .bind(move |(_b, measured_q)| apply_u(Unitary::h(&measured_q)).then(q_return(())))
    });
}
