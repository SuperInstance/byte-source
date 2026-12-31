//! Isolated Unix termios for read-only serial open.
//!
//! Safe Rust cannot call `isatty`, `tcgetattr`, `tcsetattr`, `cfmakeraw`,
//! `cfsetispeed`, or `cfsetospeed`, and it cannot fill `libc::termios`.
//! Those calls are the only unsafe code in this crate. They set the line
//! so the process can read bytes. They do not write payload bytes to the
//! device.

use std::fs::File;
use std::os::unix::io::AsRawFd;
use std::path::Path;
use std::time::Duration;

use crate::error::SourceError;

pub(crate) fn validate_baud(baud: u32) -> Result<(), SourceError> {
    baud_speed(baud).map(|_| ())
}

pub(crate) fn validate_timeout(timeout: Duration) -> Result<u8, SourceError> {
    if timeout.is_zero() {
        return Err(SourceError::InvalidTimeout);
    }
    let tenths = timeout.as_millis().div_ceil(100);
    if tenths == 0 || tenths > 255 {
        return Err(SourceError::InvalidTimeout);
    }
    Ok(tenths as u8)
}

pub(crate) fn configure_read_only(
    file: &File,
    path: &Path,
    baud: u32,
    timeout: Option<Duration>,
) -> Result<(), SourceError> {
    let fd = file.as_raw_fd();
    let is_tty = unsafe { libc::isatty(fd) };
    if is_tty != 1 {
        return Err(SourceError::NotATty {
            path: path.to_path_buf(),
        });
    }

    let speed = baud_speed(baud)?;
    let mut tio = unsafe { std::mem::zeroed::<libc::termios>() };
    if unsafe { libc::tcgetattr(fd, &mut tio) } != 0 {
        return Err(last_errno(path));
    }

    unsafe { libc::cfmakeraw(&mut tio) };
    if unsafe { libc::cfsetispeed(&mut tio, speed) } != 0 {
        return Err(last_errno(path));
    }
    if unsafe { libc::cfsetospeed(&mut tio, speed) } != 0 {
        return Err(last_errno(path));
    }

    tio.c_cflag |= libc::CREAD | libc::CLOCAL;
    tio.c_cflag &= !libc::CSIZE;
    tio.c_cflag |= libc::CS8;

    match timeout {
        None => {
            tio.c_cc[libc::VMIN] = 1;
            tio.c_cc[libc::VTIME] = 0;
        }
        Some(duration) => {
            tio.c_cc[libc::VMIN] = 0;
            tio.c_cc[libc::VTIME] = validate_timeout(duration)?;
        }
    }

    if unsafe { libc::tcsetattr(fd, libc::TCSANOW, &tio) } != 0 {
        return Err(last_errno(path));
    }
    Ok(())
}

fn last_errno(path: &Path) -> SourceError {
    SourceError::from_io(
        Some(path.to_path_buf()),
        std::io::Error::last_os_error(),
    )
}

fn baud_speed(baud: u32) -> Result<libc::speed_t, SourceError> {
    let speed = match baud {
        50 => libc::B50,
        75 => libc::B75,
        110 => libc::B110,
        134 => libc::B134,
        150 => libc::B150,
        200 => libc::B200,
        300 => libc::B300,
        600 => libc::B600,
        1200 => libc::B1200,
        1800 => libc::B1800,
        2400 => libc::B2400,
        4800 => libc::B4800,
        9600 => libc::B9600,
        19200 => libc::B19200,
        38400 => libc::B38400,
        57600 => libc::B57600,
        115200 => libc::B115200,
        230400 => libc::B230400,
        #[cfg(any(target_os = "linux", target_os = "android"))]
        460800 => libc::B460800,
        #[cfg(any(target_os = "linux", target_os = "android"))]
        500000 => libc::B500000,
        #[cfg(any(target_os = "linux", target_os = "android"))]
        576000 => libc::B576000,
        #[cfg(any(target_os = "linux", target_os = "android"))]
        921600 => libc::B921600,
        #[cfg(any(target_os = "linux", target_os = "android"))]
        1000000 => libc::B1000000,
        #[cfg(any(target_os = "linux", target_os = "android"))]
        1152000 => libc::B1152000,
        #[cfg(any(target_os = "linux", target_os = "android"))]
        1500000 => libc::B1500000,
        #[cfg(any(target_os = "linux", target_os = "android"))]
        2000000 => libc::B2000000,
        #[cfg(any(target_os = "linux", target_os = "android"))]
        2500000 => libc::B2500000,
        #[cfg(any(target_os = "linux", target_os = "android"))]
        3000000 => libc::B3000000,
        #[cfg(any(target_os = "linux", target_os = "android"))]
        3500000 => libc::B3500000,
        #[cfg(any(target_os = "linux", target_os = "android"))]
        4000000 => libc::B4000000,
        other => return Err(SourceError::UnsupportedBaud { baud: other }),
    };
    Ok(speed)
}
