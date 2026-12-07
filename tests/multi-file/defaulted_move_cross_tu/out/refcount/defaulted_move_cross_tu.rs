extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(CppRecord, DefaultInitializable, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Conversions)]
#[conversions(move)]
#[constructor(constructor_1, i32)]
#[byte_size(32)]
pub struct S {
    #[offset(0)]
    #[byte_size(24)]
    pub v: CxxVector<i32, CxxStdAllocator<i32>>,
    #[offset(24)]
    #[byte_size(8)]
    #[array_len(2)]
    pub n: Box<[i32]>,
}
impl S {
    pub fn constructor_1(this: Ptr<Self>, x: i32) {
        let x: Value<i32> = Rc::new(RefCell::new(x));
        field!(this, v).write({object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, (({ ( (*x.borrow()) as usize )  }), (x .as_pointer() ).bind::<LvalueRef<Const<i32 >>>()) )); move_constructed(&__v.as_pointer())} );
        field!(this, n).write(Box::new([(*x.borrow()), ((*x.borrow()) + 1)]));
    }
}
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(24)]
pub struct T {
    #[offset(0)]
    #[byte_size(24)]
    pub v: CxxVector<i32, CxxStdAllocator<i32>>,
}
impl T {
    pub fn size(this: Ptr<Self>) -> i32 {
        return ((CxxVector::size(
            (field_ptr!(this, v)).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>(),
        )) as i32);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for T {
    fn default() -> Self {
        {
            T {
                v: {
                    object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
                    move_constructed(&__v.as_pointer())
                },
            }
        }
    }
}
pub fn sum_0(s: Ptr<S>) -> i32 {
    return ({
        ({
            ((CxxVector::size(
                (field_ptr!(s, v)).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>(),
            )) as i32)
        } + { (array_elem!(s, n, 0).read()) })
    } + { (array_elem!(s, n, 1).read()) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(s, S::constructor_1(2));
    assert!((({ sum_0(s.as_pointer(),) }) == 7));
    assert!((({ shuffle_1(3,) }) == 10));
    let t: Value<T> = Rc::new(RefCell::new(T {
        v: {
            object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 1 , 2 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<i32 >>>(),) ));
            move_constructed(&__v.as_pointer())
        },
    }));
    assert!((({ T::size(t.as_pointer(),) }) == 2));
    return 0;
}
impl S {}
impl T {}
pub fn shuffle_1(mut x: i32) -> i32 {
    object!(a, S::constructor_1(x));
    object!(b, S, |b| <S as MoveConstructible>::move_constructor(
        b.clone(),
        RvalueRef::bind(a.as_pointer())
    ));
    assert!(CxxVector::empty(
        (field_ptr!(a.as_pointer(), v))
            .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
    ));
    object!(c, S::constructor_1(1));
    assign!(c = RvalueRef(b));
    assert!(CxxVector::empty(
        (field_ptr!(b.as_pointer(), v))
            .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
    ));
    let t: Value<T> = Rc::new(RefCell::new(T {
        v: {
            object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 1 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<i32 >>>(),) ));
            move_constructed(&__v.as_pointer())
        },
    }));
    object!(u, T, |u| <T as MoveConstructible>::move_constructor(
        u.clone(),
        RvalueRef::bind(t.as_pointer())
    ));
    let w: Value<T> = Rc::new(RefCell::new(<T>::default()));
    assign!(w = RvalueRef(u));
    assert!(
        ((({ T::size(t.as_pointer(),) }) == 0) && (({ T::size(u.as_pointer(),) }) == 0))
            && (({ T::size(w.as_pointer(),) }) == 1)
    );
    return ({ sum_0(c.as_pointer()) });
}
pub fn __cpp2rust_init_globals() {}
