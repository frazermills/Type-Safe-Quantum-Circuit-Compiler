#!/usr/bin/env python3
import sys
from qiskit import qasm3
from qiskit_aer import AerSimulator
from qiskit import transpile

def validate_and_run(file_path):
    with open(file_path, 'r') as f:
        qasm_str = f.read()

    try:
        circuit = qasm3.loads(qasm_str)
        print("parsed OpenQASM 3.0 string")
        print(f"   -> Circuit Depth: {circuit.depth()}")
        print(f"   -> Qubit Count: {circuit.num_qubits}")
    except Exception as e:
        print(f"Syntax Error: the qasm output was invalid")
        print(e)
        sys.exit(1)

    try:
        simulator = AerSimulator()
        compiled_circuit = transpile(circuit, simulator)
        
        # run the simulation
        job = simulator.run(compiled_circuit, shots=1024)
        result = job.result()
        counts = result.get_counts(compiled_circuit)

        print(f"Results: {counts}")
            
    except Exception as e:
        print(f"Some sort of execution error")
        print(e)
        sys.exit(1)

if __name__ == "__main__":
    if len(sys.argv) < 2:
        print("Usage: python validator.py <path_to_file.qasm>")
        sys.exit(1)
        
    target_file = sys.argv[1]
    validate_and_run(target_file)
