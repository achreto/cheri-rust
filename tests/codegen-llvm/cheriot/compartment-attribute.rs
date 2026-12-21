//@ only-riscv32cheriot-unknown-cheriotrtos
//@ compile-flags: -Copt-level=0

// Objectives:
//
// 1. Ensure that when a crate has the `cheri_compartment` attribute the
//    functions visible from other crates (and only those) have the correct
//    CC.
//
// 2. Verify that the `extern "C"` functions with the `cheri_compartment`
//    attribute are correctly generated (i.e. they have the correct CC),
//    whatever their visibility, and that `extern "C"` functions without it
//    are ordinary functions even in a crate with a compartment.
//
// 3. Only compartment entry points get `interrupt-state`: LLVM gives every
//    function with that attribute an export table entry.
//
// Note that the `#[no_mangle]` attributes here don't have a role, they are
// just to force rustc keep the functions in the LLVM IR. Also note that
// the order of definitions and declarations here follows the order of what
// will appear in the LLVM IR.

#![no_std]
#![feature(cheriot_attributes)]
#![crate_type = "lib"]
#![cheri_compartment = "comp1"]

// Public, should be visibile from other crates too: should be marked with the
// compartment CC. Notice that there is no annotation on the function; the fact
// that it belongs to a compartment is due to the crate-wide annotation at the
// top.
#[no_mangle]
// CHECK:  define dso_local cheriot_compartmentcalleecc void @public() unnamed_addr addrspace(200) #[[ENTRY:[0-9]+]]
pub fn public() {
    unsafe {
        // Other compartment; needs cheriot_compartmentcallcc.
        // CHECK: call cheriot_compartmentcallcc addrspace(200) void @comp2_entrypoint()
        comp2_entrypoint();

        // Same as above: it's here just to check that the attribute works on blocks.
        // CHECK: call cheriot_compartmentcallcc addrspace(200) void @comp3_entrypoint()
        comp3_entrypoint();

        // This one is in the same compartment: should be cheriot_compartmentcalleecc.
        // CHECK: call cheriot_compartmentcalleecc addrspace(200) void @other_comp1_entrypoint()
        other_comp1_entrypoint();

        // Declared in a private `extern` block: still a compartment call.
        // CHECK: call cheriot_compartmentcallcc addrspace(200) void @private_comp2_entrypoint()
        private_comp2_entrypoint();

        // No annotation: an ordinary function (for instance in another C
        // file of this compartment), not an entry point of `comp1`.
        // CHECK: call addrspace(200) void @ordinary_function()
        ordinary_function();
    }

    // Public within the `prv` module but not exposed externally; normal CC.
    // CHECK: call addrspace(200) void @_RNvNtCsggRB0ItIQTK_21compartment_attribute3prv17not_an_entrypoint()
    prv::not_an_entrypoint();
}

mod prv {
    // Public, but shouldn't be marked with the compartment CC, since it's
    // effectively visible only in the current crate.
    // CHECK: define internal void @_RNvNtCsggRB0ItIQTK_21compartment_attribute3prv17not_an_entrypoint() unnamed_addr addrspace(200) #[[INTERNAL:[0-9]+]]
    pub fn not_an_entrypoint() {}
}

pub mod public {
    // Public, just via a slightly less direct route.
    #[no_mangle]
    // CHECK: define dso_local cheriot_compartmentcalleecc void @nested_entrypoint() unnamed_addr addrspace(200) #[[ENTRY]]
    pub fn nested_entrypoint() {}
}

// Not public: no compartment CC.
#[no_mangle]
// CHECK: define dso_local void @not_public() unnamed_addr addrspace(200) #[[INTERNAL]]
fn not_public() {
    prv::not_an_entrypoint();
}

unsafe extern "C" {
    // Notice that real applications here most likely would want to use the
    // `#[link_name]` attribute to use the Itanium ABI-mangled name of the
    // export.
    #[cheri_compartment = "comp2"]
    // CHECK: declare dso_local cheriot_compartmentcallcc void @comp2_entrypoint() unnamed_addr addrspace(200) #[[COMP2:[0-9]+]]
    pub fn comp2_entrypoint();
}

// Compartment annotations should work on extern blocks too.
#[cheri_compartment = "comp3"]
unsafe extern "C" {
    // CHECK: declare dso_local cheriot_compartmentcallcc void @comp3_entrypoint() unnamed_addr addrspace(200) #[[COMP3:[0-9]+]]
    pub fn comp3_entrypoint();
}

// Compartment annotations should work on extern blocks too.
#[cheri_compartment = "comp1"]
unsafe extern "C" {
    // CHECK: declare dso_local cheriot_compartmentcalleecc void @other_comp1_entrypoint() unnamed_addr addrspace(200) #[[ENTRY]]
    pub fn other_comp1_entrypoint();
}

// Not visible outside the crate, but in another compartment.
#[cheri_compartment = "comp2"]
unsafe extern "C" {
    // CHECK: declare dso_local cheriot_compartmentcallcc void @private_comp2_entrypoint() unnamed_addr addrspace(200) #[[COMP2]]
    fn private_comp2_entrypoint();
}

// No annotation: not in a known compartment, even though the crate is in one.
unsafe extern "C" {
    // CHECK: declare dso_local void @ordinary_function() unnamed_addr addrspace(200) #[[ORDINARY:[0-9]+]]
    pub fn ordinary_function();
}

// Attributes are sorted, so `interrupt-state` would come between these two.
// CHECK-DAG: attributes #[[INTERNAL]] = { {{.*}}"cheri-compartment"="comp1" "target-cpu"
// CHECK-DAG: attributes #[[ENTRY]] = { {{.*}}"cheri-compartment"="comp1" "interrupt-state"="enabled"
// CHECK-DAG: attributes #[[COMP2]] = { {{.*}}"cheri-compartment"="comp2"
// CHECK-DAG: attributes #[[COMP3]] = { {{.*}}"cheri-compartment"="comp3"
// CHECK-DAG: attributes #[[ORDINARY]] = { nounwind "target-cpu"
