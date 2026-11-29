extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, CppFrom)]
#[cpp_from(i32, new, value)]
#[byte_size(16)]
pub struct p1_default_member_initializer_names_object_Holder {
    #[offset(0)]
    #[byte_size(8)]
    pub self_: Ptr<p1_default_member_initializer_names_object_Holder>,
    #[offset(8)]
    pub value: i32,
}
impl Default for p1_default_member_initializer_names_object_Holder {
    fn default() -> Self {
        {
            p1_default_member_initializer_names_object_Holder {
                self_: (*self).clone(),
                value: 0_i32,
            }
        }
    }
}
pub fn test_0() {
    let mut holder: p1_default_member_initializer_names_object_Holder = {
        let __v: Value<p1_default_member_initializer_names_object_Holder> = Rc::new(RefCell::new(
            <p1_default_member_initializer_names_object_Holder>::zero_init(),
        ));
        p1_default_member_initializer_names_object_HolderImpl::new(&__v.as_pointer(), { 4 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((holder.value == 4));
}
#[derive(Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, CppFrom, Default)]
#[cpp_from(i32, new, value)]
#[byte_size(16)]
pub struct p1_mem_initializer_names_object_Holder {
    #[offset(0)]
    #[byte_size(8)]
    pub self_: Ptr<p1_mem_initializer_names_object_Holder>,
    #[offset(8)]
    pub value: i32,
}
pub fn test_1() {
    let mut holder: p1_mem_initializer_names_object_Holder = {
        let __v: Value<p1_mem_initializer_names_object_Holder> = Rc::new(RefCell::new(
            <p1_mem_initializer_names_object_Holder>::zero_init(),
        ));
        p1_mem_initializer_names_object_HolderImpl::new(&__v.as_pointer(), { 4 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((holder.value == 5));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    return 0;
}
pub trait p1_default_member_initializer_names_object_HolderImpl {
    fn new(&self, value: i32);
}
impl p1_default_member_initializer_names_object_HolderImpl
    for Ptr<p1_default_member_initializer_names_object_Holder>
{
    fn new(&self, mut value: i32) {
        {
            let __f = (*self).clone();
            self.with_mut(|__s| __s.self_ = __f);
        }
        {
            let __f = value;
            self.with_mut(|__s| __s.value = __f);
        }
        assert!(((*self).with(|__s| __s.self_.clone()) == (*self)));
        assert!(({ (*self).with(|__s| __s.self_.clone()).with(|__s| __s.value) } == { value }));
    }
}
pub trait p1_mem_initializer_names_object_HolderImpl {
    fn new(&self, value: i32);
}
impl p1_mem_initializer_names_object_HolderImpl for Ptr<p1_mem_initializer_names_object_Holder> {
    fn new(&self, mut value: i32) {
        {
            let __f = (*self).clone();
            self.with_mut(|__s| __s.self_ = __f);
        }
        {
            let __f = value;
            self.with_mut(|__s| __s.value = __f);
        }
        assert!(((*self).with(|__s| __s.self_.clone()) == (*self)));
        {
            field!((*self).with(|__s| __s.self_.clone()), value).with_mut(|__v| *__v = *__v + 1)
        };
        assert!(((*self).with(|__s| __s.value) == (value + 1)));
    }
}
pub fn __cpp2rust_init_globals() {}
