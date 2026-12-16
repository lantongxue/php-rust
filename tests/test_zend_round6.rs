//! Tests for the round-6 modules: `Zend/zend_cpuinfo.c`
//! (`zend_cpuinfo`), `Zend/zend_hrtime.c` (`zend_hrtime`),
//! `Zend/zend_virtual_cwd.c` (`zend_virtual_cwd`) and
//! `Zend/zend_ini.c` (`zend_ini`).
//!
//! - cpuinfo: `zend_cpu_startup()` runs the real CPUID/XGETBV
//!   detection (via the stable `__cpuid_count` / `_xgetbv`
//!   intrinsics) and `zend_cpu_supports(ZEND_CPU_FEATURE_SSE2)`
//!   reports true on this x86-64 VM.
//! - virtual_cwd: `virtual_cwd_startup()` + `virtual_cwd_activate()`
//!   then `virtual_getcwd_ex()` returns the process working
//!   directory. (Needs the MM guard: activate uses `_emalloc`.)
//! - ini: `zend_ini_startup()` + `zend_register_ini_entries_ex()`
//!   with a two-entry def table, then `zend_ini_string` /
//!   `zend_ini_long` read the defaults back; a missing directive
//!   reads as NULL / 0. (Needs the MM guard and the
//!   request-time interned-strings activation: registering an
//!   entry calls `zend_string_init_interned`.)
//! - hrtime: `zend_startup_hrtime()` is an empty no-op on Linux;
//!   the test just calls it to prove it links and returns.
//!
//! The closure/generator/enum end-to-end tests live in
//! test_zend_language_scanner.rs (the full
//! `zend_register_default_classes` sequence runs there).

use php_c2rust::zend::MODULE_PERSISTENT;
use php_c2rust::zend_cpuinfo as cpu;
use php_c2rust::zend_hrtime as hr;
use php_c2rust::zend_ini as ini;
use php_c2rust::zend_string::zend_interned_strings_activate;
use php_c2rust::zend_virtual_cwd as vc;
use std::ffi::{c_char, CStr};
use std::sync::Once;

static ACTIVATE_INTERNED: Once = Once::new();

fn activate_interned_strings() {
    ACTIVATE_INTERNED.call_once(|| unsafe { zend_interned_strings_activate() });
}

#[test]
fn cpuinfo_startup_reports_architecture_features() {
    // Repeated startup must not change the feature snapshot.
    cpu::zend_cpu_startup();
    let sse2 = cpu::zend_cpu_supports(cpu::ZEND_CPU_FEATURE_SSE2);
    cpu::zend_cpu_startup();
    assert_eq!(cpu::zend_cpu_supports(cpu::ZEND_CPU_FEATURE_SSE2), sse2);

    #[cfg(target_arch = "x86_64")]
    assert_ne!(sse2, 0, "SSE2 is mandatory on x86-64");

    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    {
        assert_eq!(sse2, 0);
        assert_eq!(cpu::zend_cpu_supports_sse42(), 0);
        assert_eq!(cpu::zend_cpu_supports_avx2(), 0);
    }
}

#[test]
fn hrtime_startup_is_noop() {
    unsafe {
        hr::zend_startup_hrtime();
    }
}

#[test]
fn virtual_cwd_getcwd_matches_process_cwd() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        vc::virtual_cwd_startup();
        vc::virtual_cwd_activate();
        let mut len: usize = 0;
        let cwd = vc::virtual_getcwd_ex(&mut len);
        assert!(!cwd.is_null(), "virtual_getcwd_ex must return a path");
        assert!(len > 0);
        let got = CStr::from_ptr(cwd).to_str().unwrap().to_owned();
        let expected = std::env::current_dir().unwrap();
        assert_eq!(got, expected.to_str().unwrap());
        assert_eq!(len, got.len());
        vc::virtual_cwd_deactivate();
        vc::virtual_cwd_shutdown();
    }
}

#[test]
fn ini_startup_register_lookup() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        activate_interned_strings();
        ini::zend_ini_startup();
        // A directive that was never registered reads as NULL / 0.
        let missing = c"no_such_directive".as_ptr() as *const c_char;
        assert!(ini::zend_ini_string(missing, 17, 0).is_null());
        assert_eq!(ini::zend_ini_long(missing, 17, 0), 0);

        let defs = [
            ini::zend_ini_entry_def {
                name: c"test.round6".as_ptr() as *const c_char,
                on_modify: None,
                mh_arg1: std::ptr::null_mut(),
                mh_arg2: std::ptr::null_mut(),
                mh_arg3: std::ptr::null_mut(),
                value: c"hello".as_ptr() as *const c_char,
                displayer: None,
                value_length: 5,
                name_length: 11,
                modifiable: ini::ZEND_INI_USER as u8,
            },
            ini::zend_ini_entry_def {
                name: c"test.round6.num".as_ptr() as *const c_char,
                on_modify: None,
                mh_arg1: std::ptr::null_mut(),
                mh_arg2: std::ptr::null_mut(),
                mh_arg3: std::ptr::null_mut(),
                value: c"42".as_ptr() as *const c_char,
                displayer: None,
                value_length: 2,
                name_length: 15,
                modifiable: ini::ZEND_INI_USER as u8,
            },
            std::mem::zeroed::<ini::zend_ini_entry_def>(),
        ];
        let rc = ini::zend_register_ini_entries_ex(
            defs.as_ptr(),
            0,
            MODULE_PERSISTENT,
        );
        assert_eq!(rc, 0, "zend_register_ini_entries_ex must succeed");

        let name = c"test.round6".as_ptr() as *const c_char;
        let s = ini::zend_ini_string(name, 11, 0);
        assert!(!s.is_null());
        assert_eq!(CStr::from_ptr(s).to_str().unwrap(), "hello");

        let num_name = c"test.round6.num".as_ptr() as *const c_char;
        assert_eq!(ini::zend_ini_long(num_name, 15, 0), 42);
    }
}

use php_c2rust_standard::ext_standard_array as arr;
use php_c2rust::zend_execute_API as eapi;
use php_c2rust::zend_hash::{_zend_new_array, zend_hash_index_add_new, zend_hash_num_elements};
use php_c2rust::zend_variables::zval_ptr_dtor;

/// A fake call frame for calling a `zif_*` function directly (same
/// pattern as test_zend_API.rs's FakeFrame, but with
/// ext_standard_array's layout-identical types): a zeroed buffer of
/// `ZEND_CALL_FRAME_SLOT + n` zvals; the argument zvals follow the
/// `zend_execute_data` at the front. Installing sets
/// `EG(current_execute_data)`; dropping restores it to NULL.
struct FakeFrame {
    buf: Vec<arr::zval>,
}

impl FakeFrame {
    unsafe fn new(args: &[arr::zval]) -> Self {
        let nslots = arr::ZEND_CALL_FRAME_SLOT as usize + args.len();
        let mut buf: Vec<arr::zval> = vec![std::mem::zeroed(); nslots];
        for (i, a) in args.iter().enumerate() {
            buf[arr::ZEND_CALL_FRAME_SLOT as usize + i] = *a;
        }
        let ed = buf.as_mut_ptr() as *mut arr::zend_execute_data;
        (*ed).This.u2.num_args = args.len() as u32;
        let mut frame = FakeFrame { buf };
        frame.install();
        frame
    }

    unsafe fn install(&mut self) {
        eapi::executor_globals.current_execute_data =
            self.buf.as_mut_ptr() as *mut _;
    }

    unsafe fn execute_data(&mut self) -> *mut arr::zend_execute_data {
        self.buf.as_mut_ptr() as *mut arr::zend_execute_data
    }
}

impl Drop for FakeFrame {
    fn drop(&mut self) {
        unsafe {
            eapi::executor_globals.current_execute_data = std::ptr::null_mut();
        }
    }
}

/// Build a packed array of the given longs (zend_hash types; the
/// caller owns the returned HashTable and must destroy it — or wrap
/// it in an array zval and dtor that).
unsafe fn make_long_array(vals: &[i64]) -> *mut php_c2rust::zend_hash::HashTable {
    let ht = _zend_new_array(vals.len() as u32);
    assert!(!ht.is_null());
    for (i, v) in vals.iter().enumerate() {
        let mut elem: php_c2rust::zend_hash::zval = std::mem::zeroed();
        elem.value.lval = *v;
        elem.u1.type_info = 4; // IS_LONG
        assert!(!zend_hash_index_add_new(ht, i as u64, &mut elem).is_null());
    }
    ht
}

#[test]
fn ext_standard_array_zif_count() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        // count([1, 2, 3]) == 3
        let ht = make_long_array(&[1, 2, 3]);
        let mut arg: arr::zval = std::mem::zeroed();
        arg.value.arr = ht as *mut _;
        arg.u1.type_info = arr::IS_ARRAY_EX as u32;
        let mut frame = FakeFrame::new(&[arg]);
        let mut ret: arr::zval = std::mem::zeroed();
        arr::zif_count(frame.execute_data(), &mut ret);
        assert_eq!(ret.u1.type_info, arr::IS_LONG as u32);
        assert_eq!(ret.value.lval, 3);
        drop(frame);
        // The hash takes over the elements; the array zval owns the table.
        zval_ptr_dtor(&mut arg as *mut _ as *mut php_c2rust::zend_variables::zval);

        // count([]) == 0
        let ht0 = make_long_array(&[]);
        let mut arg0: arr::zval = std::mem::zeroed();
        arg0.value.arr = ht0 as *mut _;
        arg0.u1.type_info = arr::IS_ARRAY_EX as u32;
        let mut frame0 = FakeFrame::new(&[arg0]);
        let mut ret0: arr::zval = std::mem::zeroed();
        arr::zif_count(frame0.execute_data(), &mut ret0);
        assert_eq!(ret0.u1.type_info, arr::IS_LONG as u32);
        assert_eq!(ret0.value.lval, 0);
        drop(frame0);
        zval_ptr_dtor(&mut arg0 as *mut _ as *mut php_c2rust::zend_variables::zval);
    }
}

#[test]
fn ext_standard_array_php_array_merge() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let dest = make_long_array(&[1, 2]);
        let src = make_long_array(&[3]);
        // php_array_merge returns 1 on success, 0 on failure
        // (a plain C bool, not SUCCESS/FAILURE).
        let rc = arr::php_array_merge(
            dest as *mut _,
            src as *mut _,
        );
        assert_eq!(rc, 1);
        assert_eq!(zend_hash_num_elements(dest), 3);
        // The merged-in value is at index 2.
        let found = php_c2rust::zend_hash::zend_hash_index_find(dest, 2);
        assert!(!found.is_null());
        assert_eq!((*found).value.lval, 3);
        php_c2rust::zend_hash::zend_hash_destroy(dest);
        php_c2rust::zend_hash::zend_hash_destroy(src);
    }
}
