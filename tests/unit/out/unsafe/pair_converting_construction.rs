extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    ConstructibleFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[constructible_from(i32, construct, value)]
pub struct Celsius {
    pub degrees: i32,
}
impl Celsius {
    pub unsafe fn construct(&mut self, mut d: i32) {
        (&raw mut self.degrees).write(d);
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    ConstructibleFromUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct Meters {
    pub value: i32,
}
impl ConversionFunctionUnsafe<i32, LvalueRefUnsafe<Const<Meters>>> for Meters {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Meters>>, to: *mut i32) {
        let this = unsafe { &*(this.as_ptr() as *const Meters) };
        to.write(this.value);
        return;
    }
}
impl ImplicitConversionFunctionUnsafe<i32, LvalueRefUnsafe<Const<Meters>>> for Meters {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    ConstructibleFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[constructible_from(Celsius, construct, ptr)]
pub struct Label {
    pub id: i32,
}
impl Label {
    pub unsafe fn construct(&mut self, c: *const Celsius) {
        (&raw mut self.id).write((*c).degrees);
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    ConstructibleFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[constructible_from(Celsius, construct_1, ptr)]
#[constructible_from_move(Celsius, construct_2, ptr)]
pub struct Owner {
    pub taken: i32,
    pub copied: i32,
}
impl Owner {
    pub unsafe fn construct_1(&mut self, c: *const Celsius) {
        (&raw mut self.taken).write(0);
        (&raw mut self.copied).write((*c).degrees);
    }
    pub unsafe fn construct_2(&mut self, c: *mut Celsius) {
        (&raw mut self.taken).write((*c).degrees);
        (&raw mut self.copied).write(0);
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    ConstructibleFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[constructible_from(Celsius, construct, value)]
pub struct Holder {
    pub value: i32,
}
impl Holder {
    pub unsafe fn construct(&mut self, mut c: Celsius) {
        (&raw mut self.value).write(c.degrees);
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    ConstructibleFromUnsafe,
    TriviallyCopyableUnsafe,
)]
#[constructible_from(i32, construct, value)]
pub struct Fallback {
    pub value: i32,
}
impl Fallback {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.value).write(v);
    }
}
impl ConstructibleFromUnsafe<()> for Fallback {
    unsafe fn constructor(&mut self, _: ()) {
        unsafe {
            Fallback::construct(&mut *self, -1_i32);
        }
    }
}
impl Default for Fallback {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Fallback = <Fallback>::zero_init();
                Fallback::construct(&mut __v, -1_i32);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct Counter {
    pub hits: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    ConstructibleFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[constructible_from(Counter, construct, mut_ptr)]
pub struct Observer {
    pub seen: i32,
}
impl Observer {
    pub unsafe fn construct(&mut self, c: *mut Counter) {
        (&raw mut self.seen).write((*c).hits);
        (*c).hits.postfix_inc();
    }
}
impl Tag {
    pub unsafe fn construct(&mut self, u: *const Celsius) {
        (&raw mut self.code).write((((*u).degrees) + (100)));
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    ConstructibleFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[constructible_from(Celsius, construct, ptr)]
pub struct Tag {
    pub code: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    ConstructibleFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[constructible_from(*const libc::c_char , construct, value)]
pub struct Name {
    pub len: i32,
}
impl Name {
    pub unsafe fn construct(&mut self, mut s: *const libc::c_char) {
        (&raw mut self.len).write(0);
        'loop_: while ((*s.offset((self.len) as isize)) != 0) {
            self.len.prefix_inc();
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut widened: (i64, u32) = ((-1_i32 as i64), 2_u32);
    assert!(((widened.0) == (-1_i64)));
    assert!(((widened.1) == (2_u32)));
    let mut from_ints: (Celsius, Celsius) = (
        {
            let mut __v: Celsius = <Celsius>::zero_init();
            Celsius::construct(&mut __v, 1);
            __v
        },
        {
            let mut __v: Celsius = <Celsius>::zero_init();
            Celsius::construct(&mut __v, 2);
            __v
        },
    );
    assert!(((from_ints.0.degrees) == (1)));
    assert!(((from_ints.1.degrees) == (2)));
    let mut m: Meters = Meters { value: 7 };
    let mut from_operators: (i32, i64) = (
        {
            let mut __v: i32 = 0_i32;
            Meters::conversion_function(LvalueRefUnsafe::bind(&mut m), &mut __v);
            __v
        },
        ({
            let mut __v: i32 = 0_i32;
            Meters::conversion_function(LvalueRefUnsafe::bind(&mut m), &mut __v);
            __v
        } as i64),
    );
    assert!(((from_operators.0) == (7)));
    assert!(((from_operators.1) == (7_i64)));
    let mut from_moved_pair: (i64, f64) = match ((&mut (3, 4) as *mut (i32, i32)),) {
        (__tmp_0,) => {
            let mut __first = std::mem::MaybeUninit::<i64>::uninit();
            ConstructibleFromUnsafe::constructor(
                &mut *__first.as_mut_ptr(),
                (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_0).0),),
            );
            let mut __second = std::mem::MaybeUninit::<f64>::uninit();
            ConstructibleFromUnsafe::constructor(
                &mut *__second.as_mut_ptr(),
                (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_0).1),),
            );
            (__first.assume_init(), __second.assume_init())
        }
    };
    assert!(((from_moved_pair.0) == (3_i64)));
    assert!(((from_moved_pair.1) == (4_f64)));
    let mut ints: (i32, i32) = (5, 6);
    let mut from_copied_pair: (Celsius, i64) = {
        let mut __first = std::mem::MaybeUninit::<Celsius>::uninit();
        ConstructibleFromUnsafe::constructor(
            &mut *__first.as_mut_ptr(),
            (LvalueRefUnsafe::<Const<i32>>::bind(&raw const ints.0),),
        );
        let mut __second = std::mem::MaybeUninit::<i64>::uninit();
        ConstructibleFromUnsafe::constructor(
            &mut *__second.as_mut_ptr(),
            (LvalueRefUnsafe::<Const<i32>>::bind(&raw const ints.1),),
        );
        (__first.assume_init(), __second.assume_init())
    };
    assert!(((from_copied_pair.0.degrees) == (5)));
    assert!(((from_copied_pair.1) == (6_i64)));
    let mut meters: (Meters, Meters) = ((Meters { value: 8 }), (Meters { value: 9 }));
    let mut from_operator_pair: (i32, i32) = {
        let mut __first = std::mem::MaybeUninit::<i32>::uninit();
        ConstructibleFromUnsafe::constructor(
            &mut *__first.as_mut_ptr(),
            (LvalueRefUnsafe::<Const<Meters>>::bind(&raw const meters.0),),
        );
        let mut __second = std::mem::MaybeUninit::<i32>::uninit();
        ConstructibleFromUnsafe::constructor(
            &mut *__second.as_mut_ptr(),
            (LvalueRefUnsafe::<Const<Meters>>::bind(&raw const meters.1),),
        );
        (__first.assume_init(), __second.assume_init())
    };
    assert!(((from_operator_pair.0) == (8)));
    assert!(((from_operator_pair.1) == (9)));
    let mut celsius: (Celsius, Celsius) = (
        {
            let mut __v: Celsius = <Celsius>::zero_init();
            Celsius::construct(&mut __v, 10);
            __v
        },
        {
            let mut __v: Celsius = <Celsius>::zero_init();
            Celsius::construct(&mut __v, 11);
            __v
        },
    );
    let mut from_record_pair: (Label, Owner) = {
        let mut __first = std::mem::MaybeUninit::<Label>::uninit();
        ConstructibleFromUnsafe::constructor(
            &mut *__first.as_mut_ptr(),
            (LvalueRefUnsafe::<Const<Celsius>>::bind(
                &raw const celsius.0,
            ),),
        );
        let mut __second = std::mem::MaybeUninit::<Owner>::uninit();
        ConstructibleFromUnsafe::constructor(
            &mut *__second.as_mut_ptr(),
            (LvalueRefUnsafe::<Const<Celsius>>::bind(
                &raw const celsius.1,
            ),),
        );
        (__first.assume_init(), __second.assume_init())
    };
    assert!(((from_record_pair.0.id) == (10)));
    assert!(((from_record_pair.1.copied) == (11)));
    assert!(((from_record_pair.1.taken) == (0)));
    let mut from_moved_record_pair: (Label, Owner) = match ((&mut (
        {
            let mut __v: Celsius = <Celsius>::zero_init();
            Celsius::construct(&mut __v, 12);
            __v
        },
        {
            let mut __v: Celsius = <Celsius>::zero_init();
            Celsius::construct(&mut __v, 13);
            __v
        },
    ) as *mut (Celsius, Celsius)),)
    {
        (__tmp_1,) => {
            let mut __first = std::mem::MaybeUninit::<Label>::uninit();
            ConstructibleFromUnsafe::constructor(
                &mut *__first.as_mut_ptr(),
                (RvalueRefUnsafe::<Celsius>::bind(&raw mut (*__tmp_1).0),),
            );
            let mut __second = std::mem::MaybeUninit::<Owner>::uninit();
            ConstructibleFromUnsafe::constructor(
                &mut *__second.as_mut_ptr(),
                (RvalueRefUnsafe::<Celsius>::bind(&raw mut (*__tmp_1).1),),
            );
            (__first.assume_init(), __second.assume_init())
        }
    };
    assert!(((from_moved_record_pair.0.id) == (12)));
    assert!(((from_moved_record_pair.1.taken) == (13)));
    assert!(((from_moved_record_pair.1.copied) == (0)));
    let mut from_by_value_pair: (Holder, Holder) = {
        let mut __first = std::mem::MaybeUninit::<Holder>::uninit();
        ConstructibleFromUnsafe::constructor(
            &mut *__first.as_mut_ptr(),
            (LvalueRefUnsafe::<Const<Celsius>>::bind(
                &raw const celsius.0,
            ),),
        );
        let mut __second = std::mem::MaybeUninit::<Holder>::uninit();
        ConstructibleFromUnsafe::constructor(
            &mut *__second.as_mut_ptr(),
            (LvalueRefUnsafe::<Const<Celsius>>::bind(
                &raw const celsius.1,
            ),),
        );
        (__first.assume_init(), __second.assume_init())
    };
    assert!(((from_by_value_pair.0.value) == (10)));
    assert!(((from_by_value_pair.1.value) == (11)));
    let mut from_moved_by_value_pair: (Holder, Holder) = match ((&mut (
        {
            let mut __v: Celsius = <Celsius>::zero_init();
            Celsius::construct(&mut __v, 14);
            __v
        },
        {
            let mut __v: Celsius = <Celsius>::zero_init();
            Celsius::construct(&mut __v, 15);
            __v
        },
    ) as *mut (Celsius, Celsius)),)
    {
        (__tmp_2,) => {
            let mut __first = std::mem::MaybeUninit::<Holder>::uninit();
            ConstructibleFromUnsafe::constructor(
                &mut *__first.as_mut_ptr(),
                (RvalueRefUnsafe::<Celsius>::bind(&raw mut (*__tmp_2).0),),
            );
            let mut __second = std::mem::MaybeUninit::<Holder>::uninit();
            ConstructibleFromUnsafe::constructor(
                &mut *__second.as_mut_ptr(),
                (RvalueRefUnsafe::<Celsius>::bind(&raw mut (*__tmp_2).1),),
            );
            (__first.assume_init(), __second.assume_init())
        }
    };
    assert!(((from_moved_by_value_pair.0.value) == (14)));
    assert!(((from_moved_by_value_pair.1.value) == (15)));
    object_unsafe!(defaulted, Fallback(-1_i32));
    assert!(((defaulted.value) == (-1_i32)));
    let mut from_defaulted_ctor: (Fallback, i64) = {
        let mut __first = std::mem::MaybeUninit::<Fallback>::uninit();
        ConstructibleFromUnsafe::constructor(
            &mut *__first.as_mut_ptr(),
            (LvalueRefUnsafe::<Const<i32>>::bind(&raw const ints.0),),
        );
        let mut __second = std::mem::MaybeUninit::<i64>::uninit();
        ConstructibleFromUnsafe::constructor(
            &mut *__second.as_mut_ptr(),
            (LvalueRefUnsafe::<Const<i32>>::bind(&raw const ints.1),),
        );
        (__first.assume_init(), __second.assume_init())
    };
    assert!(((from_defaulted_ctor.0.value) == (5)));
    assert!(((from_defaulted_ctor.1) == (6_i64)));
    let mut counter: Counter = Counter { hits: 3 };
    let mut forwarded_mutable_ref: (Observer, i32) = (
        {
            let mut __v: Observer = <Observer>::zero_init();
            Observer::construct(&mut __v, &mut counter);
            __v
        },
        0,
    );
    assert!(((forwarded_mutable_ref.0.seen) == (3)));
    assert!(((counter.hits) == (4)));
    let mut from_template_ctor: (Tag, Tag) = {
        let mut __first = std::mem::MaybeUninit::<Tag>::uninit();
        ConstructibleFromUnsafe::constructor(
            &mut *__first.as_mut_ptr(),
            (LvalueRefUnsafe::<Const<Celsius>>::bind(
                &raw const celsius.0,
            ),),
        );
        let mut __second = std::mem::MaybeUninit::<Tag>::uninit();
        ConstructibleFromUnsafe::constructor(
            &mut *__second.as_mut_ptr(),
            (LvalueRefUnsafe::<Const<Celsius>>::bind(
                &raw const celsius.1,
            ),),
        );
        (__first.assume_init(), __second.assume_init())
    };
    assert!(((from_template_ctor.0.code) == (110)));
    assert!(((from_template_ctor.1.code) == (111)));
    object_unsafe!(lvalue_source, Celsius(16));
    object_unsafe!(moved_source, Celsius(17));
    let mut forwarded_records: (Label, Owner) = (
        {
            let mut __v: Label = <Label>::zero_init();
            Label::construct(&mut __v, &lvalue_source);
            __v
        },
        {
            let mut __v: Owner = <Owner>::zero_init();
            Owner::construct_2(&mut __v, &mut moved_source);
            __v
        },
    );
    assert!(((forwarded_records.0.id) == (16)));
    assert!(((forwarded_records.1.taken) == (17)));
    assert!(((forwarded_records.1.copied) == (0)));
    let mut from_string_literals: (Name, Name) = (
        {
            let mut __v: Name = <Name>::zero_init();
            Name::construct(&mut __v, c"ab".as_ptr());
            __v
        },
        {
            let mut __v: Name = <Name>::zero_init();
            Name::construct(&mut __v, c"cde".as_ptr());
            __v
        },
    );
    assert!(((from_string_literals.0.len) == (2)));
    assert!(((from_string_literals.1.len) == (3)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
