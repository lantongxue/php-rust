// Round 538: hand translation of ext/pdo_firebird/pdo_firebird_utils.cpp
// (91 C++ lines; the mechanical translator has no C++ path, so this
// follows the intl precedent: faithful hand translation binding the
// underlying library through its interface, method difference recorded
// in NOTES/README).
//
// The C++ TU wraps Firebird's C++ interface (firebird/Interface.h):
//   IMaster* master = fb_get_master_interface();
//   IUtil* util = master->getUtilInterface();
//   util->getClientVersion() / encodeTime(...) / encodeDate(...)
// With the Firebird 3.0.11 client used both sides (FB_API_VER 30),
// the fb_decode_time_tz / fb_decode_timestamp_tz wrappers are
// compiled out by their `#if FB_API_VER >= 40` guard in C and are
// likewise absent here; every call site of these three functions in
// firebird_driver.c / firebird_statement.c is also under that guard,
// so with FB 3.0 they are exported but uncalled, exactly as in the
// oracle build.
//
// Interface object layout (IdlFbInterfaces.h): an interface pointer
// points at { void* cloopDummy[1]; VTable* cloopVTable; }, and each
// VTable starts { void* cloopDummy[1]; uintptr_t version; ...methods
// in declaration order }. IMaster::VTable methods: getStatus,
// getDispatcher, getPluginManager, getTimerControl, getDtc,
// registerAttachment, registerTransaction, getMetadataBuilder,
// serverMode, getUtilInterface (index 2 + 9 = 11), ...
// IUtil::VTable methods: getFbVersion, loadBlob, dumpBlob,
// getPerfCounters, executeCreateDatabase, decodeDate, decodeTime,
// encodeDate (index 2 + 7 = 9), encodeTime (10), formatStatus,
// getClientVersion (12), ...

use ::core::ffi::{c_uint, c_void};

pub type ISC_TIME = c_uint;
pub type ISC_DATE = c_uint;

extern "C" {
    fn fb_get_master_interface() -> *mut c_void;
}

/// `master->getUtilInterface()` from the C++ TU.
unsafe fn fb_util_interface() -> *mut c_void {
    let master = fb_get_master_interface();
    let vtable = *((master as *const *mut c_void).add(1)) as *const *const c_void;
    let get_util: unsafe extern "C" fn(*mut c_void) -> *mut c_void =
        ::core::mem::transmute(*vtable.add(11));
    get_util(master)
}

/// `util-><method at vtable index>` helper.
unsafe fn fb_util_method<T>(util: *mut c_void, index: usize) -> T {
    let vtable = *((util as *const *mut c_void).add(1)) as *const *const c_void;
    ::core::mem::transmute_copy(&*vtable.add(index))
}

/// Returns the client version. 0 bytes are minor version, 1 bytes are
/// major version. (Comment carried from pdo_firebird_utils.cpp.)
#[no_mangle]
pub unsafe extern "C" fn fb_get_client_version() -> c_uint {
    let util = fb_util_interface();
    let get_client_version: unsafe extern "C" fn(*mut c_void) -> c_uint =
        fb_util_method(util, 12);
    get_client_version(util)
}

#[no_mangle]
pub unsafe extern "C" fn fb_encode_time(
    hours: c_uint,
    minutes: c_uint,
    seconds: c_uint,
    fractions: c_uint,
) -> ISC_TIME {
    let util = fb_util_interface();
    let encode_time: unsafe extern "C" fn(*mut c_void, c_uint, c_uint, c_uint, c_uint) -> ISC_TIME =
        fb_util_method(util, 10);
    encode_time(util, hours, minutes, seconds, fractions)
}

#[no_mangle]
pub unsafe extern "C" fn fb_encode_date(year: c_uint, month: c_uint, day: c_uint) -> ISC_DATE {
    let util = fb_util_interface();
    let encode_date: unsafe extern "C" fn(*mut c_void, c_uint, c_uint, c_uint) -> ISC_DATE =
        fb_util_method(util, 9);
    encode_date(util, year, month, day)
}
