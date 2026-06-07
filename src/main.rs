use compiler_core::apply;
use compiler_core::backend::qasm::emit;
use compiler_core::ir::lower;
use compiler_core::ir::verify;
use compiler_core::qio::{apply_u, meas_qbit, mk_qbit, q_return, QIO};
use compiler_core::qubit::Qubit;
use compiler_core::unitary::Unitary;
use quantum_macro::quantum;

#[quantum]
fn teleport_macro(psi: Qubit) -> QIO<Qubit> {
    let epr0 = alloc!(false);
    let epr1 = alloc!(false);
    apply! { h(&epr0); cx(&epr0, &epr1); };
    apply! { cx(&psi, &epr0); h(&psi); };
    let m0 = measure!(psi);
    let m1 = measure!(epr0);
    let z_corr = if m0 {
        Unitary::z(&epr1)
    } else {
        Unitary::identity()
    };
    let x_corr = if m1 {
        Unitary::x(&epr1)
    } else {
        Unitary::identity()
    };
    apply_u(z_corr.then(x_corr)).then(q_return(epr1))
}

fn main() {
    // teleport |1> - if correct, c[2] should always be 1
    let qio_program = mk_qbit(false).bind(move |psi| {
        // apply an X gate to flip psi from |0> to |1>
        apply_u(Unitary::x(&psi)).then(
            // run the teleport protocol on the now-|1> state
            teleport_macro(psi)
                .bind(move |epr1| meas_qbit(epr1).bind(move |(_result, _measured)| q_return(()))),
        )
    });

    let circuit = lower(qio_program);

    match verify(&circuit) {
        Ok(_) => println!("{}", emit(&circuit)),
        Err(e) => e.iter().for_each(|err| eprintln!("{:?}", err)),
    }
}
