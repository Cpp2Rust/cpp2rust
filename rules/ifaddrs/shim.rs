// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    ByteRepr, Ptr, Record, Sockaddr, SockaddrIn, SockaddrIn6, SockaddrStorage, TriviallyCopyable,
    ZeroInitialization,
};
use crate::{
    CopyConstructible, DefaultConstructible, MoveConstructible, Swappable,
    TriviallyDefaultConstructible,
};
use std::mem::{offset_of, size_of};

#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
#[byte_size(size_of::<::libc::ifaddrs>())]
pub struct Ifaddrs {
    #[offset(offset_of!(::libc::ifaddrs, ifa_next))]
    pub ifa_next: Ptr<Ifaddrs>,
    #[offset(offset_of!(::libc::ifaddrs, ifa_name))]
    pub ifa_name: Ptr<i8>,
    #[offset(offset_of!(::libc::ifaddrs, ifa_flags))]
    pub ifa_flags: u32,
    #[offset(offset_of!(::libc::ifaddrs, ifa_addr))]
    pub ifa_addr: Ptr<Sockaddr>,
    #[offset(offset_of!(::libc::ifaddrs, ifa_netmask))]
    pub ifa_netmask: Ptr<Sockaddr>,
}

impl Ifaddrs {
    pub fn from_interface_address(ifa: &nix::ifaddrs::InterfaceAddress) -> Self {
        fn mk_addr(ss: Option<&nix::sys::socket::SockaddrStorage>) -> Ptr<Sockaddr> {
            match ss {
                None => Ptr::null(),
                Some(a) => match (a.as_sockaddr_in(), a.as_sockaddr_in6()) {
                    (Some(v4), _) => {
                        let l = ::libc::sockaddr_in::from(*v4);
                        let st = Ptr::alloc(SockaddrStorage::default());
                        st.reinterpret_cast::<SockaddrIn>()
                            .write(SockaddrIn::from_libc(&l));
                        st.reinterpret_cast::<Sockaddr>()
                    }
                    (None, Some(v6)) => {
                        let l = ::libc::sockaddr_in6::from(*v6);
                        let st = Ptr::alloc(SockaddrStorage::default());
                        st.reinterpret_cast::<SockaddrIn6>()
                            .write(SockaddrIn6::from_libc(&l));
                        st.reinterpret_cast::<Sockaddr>()
                    }
                    (None, None) => Ptr::null(),
                },
            }
        }
        Ifaddrs {
            ifa_name: Ptr::alloc_c_str(ifa.interface_name.as_bytes()),
            ifa_flags: ifa.flags.bits() as u32,
            ifa_addr: mk_addr(ifa.address.as_ref()),
            ifa_netmask: mk_addr(ifa.netmask.as_ref()),
            ..Default::default()
        }
    }
}

impl ByteRepr for ::libc::ifaddrs {}

crate::constructor::impl_trivial_copy_move!(::libc::ifaddrs,);

crate::constructor::impl_default_by_zeroed!(::libc::ifaddrs,);
