//! Blocking socket readiness for the CLI server's nonblocking accept/read loop.
use std::net::{TcpListener, TcpStream};

#[cfg(unix)]
use std::os::fd::AsRawFd;
#[cfg(windows)]
use std::os::windows::io::{AsRawSocket, AsSocket};

#[cfg(unix)]
type PollFd = libc::pollfd;
#[cfg(unix)]
const READABLE: i16 = libc::POLLIN;
#[cfg(unix)]
const CLIENT_EVENTS: i16 = READABLE | libc::POLLHUP | libc::POLLERR;

// Keep Winsock's socket width and event values at this platform boundary.
#[cfg(windows)]
#[repr(C)]
struct PollFd {
    fd: usize,
    events: i16,
    revents: i16,
}
#[cfg(windows)]
const READABLE: i16 = 0x0100; // winsock2.h: POLLRDNORM (normal TCP data)
#[cfg(windows)]
const CLIENT_EVENTS: i16 = READABLE | 0x0002 | 0x0001; // POLLHUP | POLLERR

#[cfg(windows)]
#[link(name = "ws2_32")]
unsafe extern "system" {
    fn WSAPoll(fds: *mut PollFd, count: u32, timeout: i32) -> i32;
}

pub(super) struct Ready(Vec<PollFd>);

impl Ready {
    pub(super) fn listener(&self) -> bool {
        crate::zend_type_core::flags_any_set(self.0[0].revents, READABLE)
    }

    pub(super) fn client_count(&self) -> usize {
        self.0.len() - 1
    }

    pub(super) fn client(&self, index: usize) -> bool {
        crate::zend_type_core::flags_any_set(self.0[index + 1].revents, CLIENT_EVENTS)
    }
}

pub(super) fn wait<'a>(
    listener: &TcpListener,
    clients: impl ExactSizeIterator<Item = &'a TcpStream>,
) -> Option<Ready> {
    let mut fds = Vec::with_capacity(clients.len() + 1);
    #[cfg(unix)]
    let listener_fd = listener.as_raw_fd();
    #[cfg(windows)]
    let listener_fd = usize::try_from(listener.as_socket().as_raw_socket()).ok()?;
    fds.push(PollFd { fd: listener_fd, events: READABLE, revents: 0 });
    for stream in clients {
        #[cfg(unix)]
        let fd = stream.as_raw_fd();
        #[cfg(windows)]
        let fd = usize::try_from(stream.as_socket().as_raw_socket()).ok()?;
        fds.push(PollFd { fd, events: READABLE, revents: 0 });
    }
    #[cfg(unix)]
    let count = libc::nfds_t::try_from(fds.len()).ok()?;
    #[cfg(windows)]
    let count = u32::try_from(fds.len()).ok()?;
    // SAFETY: Both system calls write at most count initialized records in
    // this private contiguous buffer and do not retain its pointer. The
    // listener and client streams are borrowed for the duration of the call.
    #[cfg(unix)]
    let rc = unsafe { libc::poll(fds.as_mut_ptr(), count, -1) };
    #[cfg(windows)]
    let rc = unsafe { WSAPoll(fds.as_mut_ptr(), count, -1) };
    (crate::zend_type_core::value_is_nonnegative(rc)).then_some(Ready(fds))
}
