//! Round 549: ext/zend_test translated mechanically with c2rust
//! from the six upstream C TUs (test.c, fiber.c, iterators.c,
//! object_handlers.c, observer.c, zend_mm_custom_handlers.c; see
//! NOTES.md), built as a standalone cdylib so extension= loads it
//! through get_module exactly like the C shared extension
//! (--enable-zend-test=shared upstream). Host Zend/PHP symbols stay
//! undefined in the .so and resolve from the loading php binary
//! (--export-dynamic, round 519), mirroring a C shared extension.
//! The six TUs talk to each other through extern "C" declarations
//! resolved by the linker, as in the C build.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, dead_code, unused_mut, unused_variables, unused_assignments, improper_ctypes)]

pub mod valist;
pub mod test;
pub mod fiber;
pub mod iterators;
pub mod object_handlers;
pub mod observer;
pub mod zend_mm_custom_handlers;
