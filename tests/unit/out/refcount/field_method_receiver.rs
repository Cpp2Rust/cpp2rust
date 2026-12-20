extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Counter {
    #[offset(0)]
    pub n: i32,
}
impl Counter {
    pub fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_pointer();
        return this.with(|__s| __s.n);
    }
    pub fn add(this: LvalueRef<Self>, mut k: i32) {
        let this = this.as_pointer();
        {
            field!(this, n).with_mut(|__v| *__v = *__v + k)
        };
    }
    pub fn self_(this: LvalueRef<Self>) -> Ptr<Counter> {
        let this = this.as_pointer();
        return (this).clone();
    }
    pub fn take(this: LvalueRef<Self>, mut other: Ptr<Counter>) {
        let this = this.as_pointer();
        {
            let __rhs = other.with(|__s| __s.n);
            field!(this, n).with_mut(|__v| *__v = *__v + __rhs)
        };
        field!(other, n).write(0);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct S {
    #[offset(0)]
    pub tag: i32,
    #[offset(4)]
    #[byte_size(4)]
    pub c: Counter,
    #[offset(8)]
    #[byte_size(8)]
    #[array_len(2)]
    pub arr: Box<[Counter]>,
    #[offset(16)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
}
impl S {
    pub fn bump(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            Counter::add(
                LvalueRef::bind(field_ptr!(this, c)),
                this.with(|__s| __s.tag),
            )
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<S>) {
        let _a0 = _a0.as_pointer();
        field!(this, tag).write({ (*_a0.upgrade().deref()).tag });
        field!(this, c).write({ (*_a0.upgrade().deref()).c });
        field!(this, arr).write(Box::<[_]>::from(std::array::from_fn::<_, 2, _>(
            |__i: usize| (*_a0.upgrade().deref()).arr[(__i) as usize],
        )));
        Constructor::construct((field_ptr!(this, v)), ((field_ptr!(_a0, v)).bind_rvalue(),));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, tag).write(0_i32);
        field!(this, c).write(<Counter>::default());
        field!(this, arr).write(
            (0..2)
                .map(|_| <Counter>::default())
                .collect::<Box<[Counter]>>(),
        );
        Constructor::construct((field_ptr!(this, v)), ());
    }
}
pub fn run_0(mut o: Ptr<S>) {
    ({ Counter::add(LvalueRef::bind(field_ptr!(o, c)), 2) });
    assert!((({ Counter::get(LvalueRef::bind(field_ptr!(o, c)),) }) == 2));
    ({
        Counter::add(
            LvalueRef::bind(array_field_ptr!(o, arr).offset((1) as isize)),
            5,
        )
    });
    assert!(
        (({
            Counter::get(LvalueRef::bind(
                array_field_ptr!(o, arr).offset((1) as isize),
            ))
        }) == 5)
    );
    ({
        Counter::add(
            LvalueRef::bind(({ Counter::self_(LvalueRef::bind(field_ptr!(o, c))) })),
            1,
        )
    });
    assert!((({ Counter::get(LvalueRef::bind(field_ptr!(o, c)),) }) == 3));
    assert!(
        ({ ({ Counter::self_(LvalueRef::bind(field_ptr!(o, c)),) }) } == { (field_ptr!(o, c)) })
    );
    ({
        Counter::take(
            LvalueRef::bind(array_field_ptr!(o, arr).offset((0) as isize)),
            (array_field_ptr!(o, arr).offset((1) as isize)),
        )
    });
    assert!(
        ((({
            Counter::get(LvalueRef::bind(
                array_field_ptr!(o, arr).offset((0) as isize),
            ))
        }) == 5)
            && (({
                Counter::get(LvalueRef::bind(
                    array_field_ptr!(o, arr).offset((1) as isize),
                ))
            }) == 0))
    );
    ({ Counter::take(LvalueRef::bind(field_ptr!(o, c)), (field_ptr!(o, c))) });
    assert!((({ Counter::get(LvalueRef::bind(field_ptr!(o, c)),) }) == 0));
    ({ S::bump(LvalueRef::bind((o).clone())) });
    assert!((({ Counter::get(LvalueRef::bind(field_ptr!(o, c)),) }) == 1));
    CxxVector::push_back_rvalue(
        (field_ptr!(o, v)).bind_lvalue(),
        ((Rc::new(RefCell::new(
            ({ Counter::get(LvalueRef::bind(field_ptr!(o, c))) }),
        )))
        .as_pointer())
        .bind_rvalue(),
    );
    assert!(
        ((CxxVector::size((field_ptr!(o, v)).bind_lvalue_const()) == 1_usize)
            && ((CxxVector::element((field_ptr!(o, v)).bind_lvalue(), (0_usize)).read()) == 1))
    );
    assert!((o.with(|__s| __s.tag) == 1));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(local, (S), |local| {
        (field_ptr!(local.clone(), tag)).write(0_i32);
        (field_ptr!(local.clone(), c)).write(<Counter>::default());
        (field_ptr!(local.clone(), arr)).write(Box::<[_]>::from([<Counter>::default(); 2]));
        Constructor::construct((field_ptr!(local.clone(), v)), ());
    });
    (*local.borrow_mut()).tag = 1;
    ({ run_0((local.as_pointer())) });
    let mut heap: Ptr<S> = {
        let __p = Ptr::alloc(<S>::zero_init());
        {
            (field_ptr!(__p.clone(), tag)).write(0_i32);
            (field_ptr!(__p.clone(), c)).write(<Counter>::default());
            (field_ptr!(__p.clone(), arr)).write(Box::<[_]>::from([<Counter>::default(); 2]));
            Constructor::construct((field_ptr!(__p.clone(), v)), ());
        };
        __p
    };
    field!(heap, tag).write(1);
    ({ run_0((heap).clone()) });
    {
        let __p = heap;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        }
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
