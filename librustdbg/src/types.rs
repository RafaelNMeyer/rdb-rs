use std::ops::{self, AddAssign};
use std::ptr::copy;

pub type Byte64 = [u8; 8];
pub type Byte128 = [u8; 16];

pub struct VirtAddr {
    addr: u64,
}

impl VirtAddr {
    pub fn new(addr: u64) -> VirtAddr {
        VirtAddr { addr }
    }
    pub fn addr(self) -> u64 {
        return self.addr;
    }
}

impl ops::Add<i64> for VirtAddr {
    type Output = Self;
    fn add(mut self, offset: i64) -> Self::Output {
        self.addr += offset as u64;
        self
    }
}

impl ops::Sub<i64> for VirtAddr {
    type Output = Self;
    fn sub(mut self, offset: i64) -> Self::Output {
        self.addr -= offset as u64;
        self
    }
}

impl ops::AddAssign<i64> for VirtAddr {
    fn add_assign(&mut self, offset: i64) {
        self.addr += offset as u64;
    }
}

impl ops::SubAssign<i64> for VirtAddr {
    fn sub_assign(&mut self, offset: i64) {
        self.addr -= offset as u64;
    }
}

pub fn to_byte128<From>(src: &From) -> Byte128 {
    // TODO: check if this initialization is legal
    let mut ret: Byte128 = [0; 16];
    unsafe {
        copy(
            (src as *const From).cast::<u8>(),
            (&mut ret as *mut Byte128).cast::<u8>(),
            size_of::<From>(),
        );
    }
    ret
}

pub fn to_byte64<From>(src: &From) -> Byte64 {
    // TODO: check if this initialization is legal
    let mut ret: Byte64 = [0; 8];
    unsafe {
        copy(
            (src as *const From).cast::<u8>(),
            (&mut ret as *mut Byte64).cast::<u8>(),
            size_of::<From>(),
        );
    }
    ret
}
