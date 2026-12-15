I will inspect the plan and the existing Ada API before porting mixing and Rachford–Rice.
I will add Ada tests first, including fixture replay for both floating types.
I will preserve the Rust validation order and arithmetic, then run the declared gate.
Only Ada task files and this required progress note will change.
The merged change contains the ports and replay suite. I checked Rust and Go arithmetic and added a regression for finite extreme K at zero vapor fraction, where the denominator must equal one.
