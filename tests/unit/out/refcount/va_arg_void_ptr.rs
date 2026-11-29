extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, Default)]
#[byte_size(16)]
pub struct registry {
    #[offset(0)]
    #[byte_size(8)]
    pub slot: AnyPtr,
    #[offset(8)]
    pub level: i64,
}
pub type field = u32;
pub const field_FIELD_SLOT: field = 0;
pub const field_FIELD_LEVEL: field = 1;
pub fn registry_update_0(mut r: Ptr<registry>, field: field, __args: Box<[VaArg]>) -> i32 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let field: Value<field> = Rc::new(RefCell::new(field));
    let mut result: i32 = 0;
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    'switch: {
        match { ((*field.borrow()) as u32) } {
            __v if __v == ((field_FIELD_SLOT as i32) as u32) => {
                let __rhs = (*ap.borrow_mut()).arg::<AnyPtr>();
                field!(r, slot).write(__rhs);
                break 'switch;
            }
            __v if __v == ((field_FIELD_LEVEL as i32) as u32) => {
                let __rhs = (*ap.borrow_mut()).arg::<i64>();
                field!(r, level).write(__rhs);
                break 'switch;
            }
            _ => {
                result = 1;
                break 'switch;
            }
        }
    };
    return result;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let r: Value<registry> = Rc::new(RefCell::new(registry {
        slot: AnyPtr::default(),
        level: 0_i64,
    }));
    let payload: Value<i32> = Rc::new(RefCell::new(7));
    assert!(
        (({
            registry_update_0(
                (r.as_pointer()),
                field_FIELD_SLOT,
                Box::new([(payload.as_pointer()).into()]),
            )
        }) == 0)
    );
    assert!(
        (({
            registry_update_0(
                (r.as_pointer()),
                field_FIELD_LEVEL,
                Box::new([(5_i64).into()]),
            )
        }) == 0)
    );
    assert!(({ ({ { (*r.borrow()).slot.clone() } } == { (payload.as_pointer()).to_any() }) }));
    assert!(
        ({
            (({ (*r.borrow()).slot.clone() }
                .reinterpret_cast::<i32>()
                .read())
                == 7)
        })
    );
    assert!(({ ({ (*r.borrow()).level } == 5_i64) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
