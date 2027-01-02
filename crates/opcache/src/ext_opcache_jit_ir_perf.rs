//! Round 559 (JIT stage 2): faithful hand translation of
//! `ext/opcache/jit/ir/ir_perf.c` (271 lines), Linux branch
//! (perf jitdump + perf map registration; the
//! NetBSD/FreeBSD/DragonFly/Solaris/Haiku/Apple variants are
//! not compiled on this target, exactly as in the C build),
//! plus the ir_elf_header type from ir_elf.h (ELF64).
//! Compile-wired behind the existing JIT degrade; not yet
//! called.

#![allow(non_camel_case_types, dead_code)]

use ::core::ffi::{c_char, c_int, c_uint, c_void};

unsafe extern "C" {
    fn snprintf(s: *mut c_char, n: usize, format: *const c_char, ...) -> c_int;
    fn fprintf(stream: *mut libc::FILE, format: *const c_char, ...) -> c_int;
    fn setlinebuf(stream: *mut libc::FILE);
}

const IR_PERF_JITDUMP_HEADER_MAGIC: u32 = 0x4A695444;
const IR_PERF_JITDUMP_HEADER_VERSION: u32 = 1;
const IR_PERF_JITDUMP_RECORD_LOAD: u32 = 0;
const IR_PERF_JITDUMP_RECORD_CLOSE: u32 = 3;

/// `typedef struct _ir_elf_header` (ir_elf.h:17-38, ELF64).
#[repr(C)]
struct ir_elf_header {
    emagic: [u8; 4],
    eclass: u8,
    eendian: u8,
    eversion: u8,
    eosabi: u8,
    eabiversion: u8,
    epad: [u8; 7],
    type_: u16,
    machine: u16,
    version: u32,
    entry: usize,
    phofs: usize,
    shofs: usize,
    flags: u32,
    ehsize: u16,
    phentsize: u16,
    phnum: u16,
    shentsize: u16,
    shnum: u16,
    shstridx: u16,
}

#[repr(C)]
struct ir_perf_jitdump_header {
    magic: u32,
    version: u32,
    size: u32,
    elf_mach_target: u32,
    reserved: u32,
    process_id: u32,
    time_stamp: u64,
    flags: u64,
}

#[repr(C)]
struct ir_perf_jitdump_record {
    event: u32,
    size: u32,
    time_stamp: u64,
}

#[repr(C)]
struct ir_perf_jitdump_load_record {
    hdr: ir_perf_jitdump_record,
    process_id: u32,
    thread_id: u32,
    vma: u64,
    code_address: u64,
    code_size: u64,
    code_id: u64,
}

static jitdump_fd: php_zend_helpers::SyncCell<c_int> = php_zend_helpers::SyncCell::new(-1);
static jitdump_mem: php_zend_helpers::SyncCell<*mut c_void> = php_zend_helpers::SyncCell::new(libc::MAP_FAILED);

fn ir_perf_timestamp() -> u64 {
    unsafe {
    let mut ts: libc::timespec = ::core::mem::zeroed();
    if libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts) != 0 {
        return 0;
    }
    (ts.tv_sec as u64 * 1000000000) + ts.tv_nsec as u64
    }
}

pub fn ir_perf_jitdump_open() -> c_int {
    unsafe {
    let mut filename = [0 as c_char; 64];
    let mut elf_hdr: ir_elf_header = ::core::mem::zeroed();
    let mut jit_hdr: ir_perf_jitdump_header = ::core::mem::zeroed();

    snprintf(
        filename.as_mut_ptr(),
        filename.len(),
        c"/tmp/jit-%d.dump".as_ptr(),
        libc::getpid(),
    );
    if php_zend_type_core::value_is_zero(ir_perf_timestamp()) {
        return 0;
    }

    // __linux__
    let fd = libc::open(c"/proc/self/exe".as_ptr(), libc::O_RDONLY);
    if php_zend_type_core::value_is_negative(fd) {
        return 0;
    }

    let ret = libc::read(
        fd,
        &mut elf_hdr as *mut ir_elf_header as *mut c_void,
        ::core::mem::size_of::<ir_elf_header>(),
    );
    libc::close(fd);

    if ret != ::core::mem::size_of::<ir_elf_header>() as isize
        || elf_hdr.emagic[0] != 0x7f
        || elf_hdr.emagic[1] != b'E'
        || elf_hdr.emagic[2] != b'L'
        || elf_hdr.emagic[3] != b'F'
    {
        return 0;
    }

    jitdump_fd.set(libc::open(
        filename.as_ptr(),
        libc::O_CREAT | libc::O_TRUNC | libc::O_RDWR,
        0o666 as c_uint,
    ));
    if php_zend_type_core::value_is_negative(jitdump_fd.get()) {
        return 0;
    }

    jitdump_mem.set(libc::mmap(
        ::core::ptr::null_mut(),
        libc::sysconf(libc::_SC_PAGESIZE) as usize,
        libc::PROT_READ | libc::PROT_EXEC,
        libc::MAP_PRIVATE,
        jitdump_fd.get(),
        0,
    ));

    if jitdump_mem.get() == libc::MAP_FAILED {
        libc::close(jitdump_fd.get());
        jitdump_fd.set(-1);
        return 0;
    }

    libc::memset(
        &mut jit_hdr as *mut ir_perf_jitdump_header as *mut c_void,
        0,
        ::core::mem::size_of::<ir_perf_jitdump_header>(),
    );
    jit_hdr.magic = IR_PERF_JITDUMP_HEADER_MAGIC;
    jit_hdr.version = IR_PERF_JITDUMP_HEADER_VERSION;
    jit_hdr.size = ::core::mem::size_of::<ir_perf_jitdump_header>() as u32;
    jit_hdr.elf_mach_target = elf_hdr.machine as u32;
    jit_hdr.process_id = libc::getpid() as u32;
    jit_hdr.time_stamp = ir_perf_timestamp();
    jit_hdr.flags = 0;
    if libc::write(
        jitdump_fd.get(),
        &jit_hdr as *const ir_perf_jitdump_header as *const c_void,
        ::core::mem::size_of::<ir_perf_jitdump_header>(),
    ) != ::core::mem::size_of::<ir_perf_jitdump_header>() as isize
    {
        return 0;
    }
    1
    }
}

pub fn ir_perf_jitdump_close() -> c_int {
    unsafe {
    let mut ret: c_int = 1;

    if php_zend_type_core::value_is_nonnegative(jitdump_fd.get()) {
        let mut rec: ir_perf_jitdump_record = ::core::mem::zeroed();
        rec.event = IR_PERF_JITDUMP_RECORD_CLOSE;
        rec.size = ::core::mem::size_of::<ir_perf_jitdump_record>() as u32;
        rec.time_stamp = ir_perf_timestamp();
        if libc::write(
            jitdump_fd.get(),
            &rec as *const ir_perf_jitdump_record as *const c_void,
            ::core::mem::size_of::<ir_perf_jitdump_record>(),
        ) != ::core::mem::size_of::<ir_perf_jitdump_record>() as isize
        {
            ret = 0;
        }
        libc::close(jitdump_fd.get());

        if jitdump_mem.get() != libc::MAP_FAILED {
            libc::munmap(
                jitdump_mem.get(),
                libc::sysconf(libc::_SC_PAGESIZE) as usize,
            );
        }
    }
    ret
    }
}

pub fn ir_perf_jitdump_register(
    name: *const c_char,
    start: *const c_void,
    size: usize,
) -> c_int {
    unsafe {
    if php_zend_type_core::value_is_nonnegative(jitdump_fd.get()) {
        static mut id: u64 = 1;
        let mut rec: ir_perf_jitdump_load_record = ::core::mem::zeroed();
        let len = libc::strlen(name);
        // __linux__: thread_id = syscall(SYS_gettid)
        let thread_id = libc::syscall(libc::SYS_gettid) as u32;

        libc::memset(
            &mut rec as *mut ir_perf_jitdump_load_record as *mut c_void,
            0,
            ::core::mem::size_of::<ir_perf_jitdump_load_record>(),
        );
        rec.hdr.event = IR_PERF_JITDUMP_RECORD_LOAD;
        rec.hdr.size =
            (::core::mem::size_of::<ir_perf_jitdump_load_record>() + len + 1 + size) as u32;
        rec.hdr.time_stamp = ir_perf_timestamp();
        rec.process_id = libc::getpid() as u32;
        rec.thread_id = thread_id;
        rec.vma = start as u64;
        rec.code_address = start as u64;
        rec.code_size = size as u64;
        rec.code_id = id;
        id += 1;

        if libc::write(
            jitdump_fd.get(),
            &rec as *const ir_perf_jitdump_load_record as *const c_void,
            ::core::mem::size_of::<ir_perf_jitdump_load_record>(),
        ) != ::core::mem::size_of::<ir_perf_jitdump_load_record>() as isize
            || libc::write(jitdump_fd.get(), name as *const c_void, len + 1) < 0
            || libc::write(jitdump_fd.get(), start, size) < 0
        {
            return 0;
        }
    }
    1
    }
}

pub fn ir_perf_map_register(
    name: *const c_char,
    start: *const c_void,
    size: usize,
) {
    unsafe {
    static mut fp: *mut libc::FILE = ::core::ptr::null_mut();

    if php_zend_type_core::ptr_is_absent(fp.is_null()) {
        let mut filename = [0 as c_char; 64];
        snprintf(
            filename.as_mut_ptr(),
            filename.len(),
            c"/tmp/perf-%d.map".as_ptr(),
            libc::getpid(),
        );
        fp = libc::fopen(filename.as_ptr(), c"w".as_ptr());
        if php_zend_type_core::ptr_is_absent(fp.is_null()) {
            return;
        }
        setlinebuf(fp);
    }
    fprintf(fp, c"%zx %zx %s\n".as_ptr(), start as usize, size, name);
    }
}
