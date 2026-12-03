extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    Memberwise,
    CopyConstructible,
    Movable,
)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct Guard__lambda_at_lambda_as_field_cpp_34_13__ {
    #[offset(0)]
    #[byte_size(1)]
    pub f: FnPtr<fn()>,
}
impl Destructible for Guard__lambda_at_lambda_as_field_cpp_34_13__ {
    fn destroy(this: Ptr<Self>) {
        ({ (*this.upgrade().deref()).f.call() });
    }
}
#[derive(
    Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, DefaultConstructible, Copyable,
)]
#[byte_size(8)]
pub struct Guard__lambda_at_lambda_as_field_cpp_45_13__ {
    #[offset(0)]
    #[byte_size(8)]
    pub f: FnPtr<fn()>,
}
impl Destructible for Guard__lambda_at_lambda_as_field_cpp_45_13__ {
    fn destroy(this: Ptr<Self>) {
        ({ (*this.upgrade().deref()).f.call() });
    }
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
)]
#[byte_size(8)]
pub struct Holder__lambda_at_lambda_as_field_cpp_39_12__ {
    #[offset(0)]
    #[byte_size(1)]
    pub f: FnPtr<fn(i32) -> i32>,
    #[offset(4)]
    pub calls: i32,
}
impl Holder__lambda_at_lambda_as_field_cpp_39_12__ {
    pub fn call(this: Ptr<Self>, mut x: i32) -> i32 {
        field!(this, calls).with_mut(|__v| __v.postfix_inc());
        return ({ (*this.upgrade().deref()).f.call(x) });
    }
}
impl Default for Holder__lambda_at_lambda_as_field_cpp_39_12__ {
    fn default() -> Self {
        {
            Holder__lambda_at_lambda_as_field_cpp_39_12__ {
                f: FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
                    {
                        return (x + 1);
                    }
                }),
                calls: 0_i32,
            }
        }
    }
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[byte_size(8)]
pub struct Holder__lambda_at_lambda_as_field_cpp_51_12__ {
    #[offset(0)]
    #[byte_size(4)]
    pub f: FnPtr<fn(i32) -> i32>,
    #[offset(4)]
    pub calls: i32,
}
impl Holder__lambda_at_lambda_as_field_cpp_51_12__ {
    pub fn call(this: Ptr<Self>, mut x: i32) -> i32 {
        field!(this, calls).with_mut(|__v| __v.postfix_inc());
        return ({ (*this.upgrade().deref()).f.call(x) });
    }
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable)]
#[byte_size(8)]
pub struct Moving__lambda_at_lambda_as_field_cpp_64_12__ {
    #[offset(0)]
    #[byte_size(1)]
    pub f: FnPtr<fn(i32) -> i32>,
    #[offset(4)]
    pub moves: i32,
}
impl ConstructibleFrom<(FnPtr<fn(i32) -> i32>,)> for Moving__lambda_at_lambda_as_field_cpp_64_12__ {
    fn constructor(this: Ptr<Self>, (f,): (FnPtr<fn(i32) -> i32>,)) {
        let f: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(f));
        field!(this, f).write((*f.borrow()).copy_from());
        field!(this, moves).write(0);
    }
}
impl ConvertibleTo<Moving__lambda_at_lambda_as_field_cpp_64_12__> for FnPtr<fn(i32) -> i32> {}
impl ConstructibleFrom<(LvalueRef<Const<FnPtr<fn(i32) -> i32>>>,)>
    for Moving__lambda_at_lambda_as_field_cpp_64_12__
{
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<FnPtr<fn(i32) -> i32>>>,)) {
        {
            <Moving__lambda_at_lambda_as_field_cpp_64_12__ as ConstructibleFrom<(
                FnPtr<fn(i32) -> i32>,
            )>>::constructor(this, (copy_constructed(src.as_pointer()),))
        }
    }
}
impl ConvertibleTo<Moving__lambda_at_lambda_as_field_cpp_64_12__>
    for LvalueRef<Const<FnPtr<fn(i32) -> i32>>>
{
}
impl ConstructibleFrom<(RvalueRef<FnPtr<fn(i32) -> i32>>,)>
    for Moving__lambda_at_lambda_as_field_cpp_64_12__
{
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<FnPtr<fn(i32) -> i32>>,)) {
        {
            <Moving__lambda_at_lambda_as_field_cpp_64_12__ as ConstructibleFrom<(
                FnPtr<fn(i32) -> i32>,
            )>>::constructor(this, (move_constructed(&src.as_pointer()),))
        }
    }
}
impl ConvertibleTo<Moving__lambda_at_lambda_as_field_cpp_64_12__>
    for RvalueRef<FnPtr<fn(i32) -> i32>>
{
}
impl ConstructibleFrom<(RvalueRef<Self>,)> for Moving__lambda_at_lambda_as_field_cpp_64_12__ {
    fn constructor(
        this: Ptr<Self>,
        (o,): (RvalueRef<Moving__lambda_at_lambda_as_field_cpp_64_12__>,),
    ) {
        let o = o.as_pointer();
        field!(this, f).write((*o.upgrade().deref()).f.move_from());
        field!(this, moves).write((o.with(|__s| __s.moves) + 1));
    }
}
impl MoveConstructible for Moving__lambda_at_lambda_as_field_cpp_64_12__ {}
impl ConvertibleTo<Moving__lambda_at_lambda_as_field_cpp_64_12__>
    for RvalueRef<Moving__lambda_at_lambda_as_field_cpp_64_12__>
{
}
impl Default for Moving__lambda_at_lambda_as_field_cpp_64_12__ {
    fn default() -> Self {
        { <Moving__lambda_at_lambda_as_field_cpp_64_12__>::zero_init() }
    }
}
pub fn wrap_0(fn_: FnPtr<fn(i32) -> i32>) -> FnPtr<fn(i32) -> i32> {
    let fn_: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(fn_));
    return lambda!(
        {
            let fn_: Value<FnPtr<fn(i32) -> i32>> =
                Rc::new(RefCell::new((*fn_.borrow()).copy_from()));
        },
        |mut x: i32| -> i32 {
            return (({ (*fn_.borrow()).call(x) }) + 1);
        }
    );
}
pub fn wrap_1(fn_: FnPtr<fn(i32) -> i32>) -> FnPtr<fn(i32) -> i32> {
    let fn_: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(fn_));
    return lambda!(
        {
            let fn_: Value<FnPtr<fn(i32) -> i32>> =
                Rc::new(RefCell::new((*fn_.borrow()).copy_from()));
        },
        |mut x: i32| -> i32 {
            return (({ (*fn_.borrow()).call(x) }) + 1);
        }
    );
}
thread_local!(
    pub static count_2: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        let g: Value<Guard__lambda_at_lambda_as_field_cpp_34_13__> =
            Rc::new(RefCell::new(Guard__lambda_at_lambda_as_field_cpp_34_13__ {
                f: FnPtr::<fn()>::new(|| {
                    (*count_2.with(Value::clone).borrow_mut()).postfix_inc();
                }),
            }));
        let _dtor_g =
            std::mem::DropGuard::new(g.clone(), |__p| Destructible::destroy(__p.as_pointer()));
        assert!((count_2.with(|rc| *rc.borrow()) == 0));
    }
    assert!((count_2.with(|rc| *rc.borrow()) == 1));
    let n: Value<Holder__lambda_at_lambda_as_field_cpp_39_12__> = Rc::new(RefCell::new(
        Holder__lambda_at_lambda_as_field_cpp_39_12__ {
            f: FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
                {
                    return (x + 1);
                }
            }),
            calls: 0,
        },
    ));
    assert!((({ Holder__lambda_at_lambda_as_field_cpp_39_12__::call(n.as_pointer(), 2,) }) == 3));
    assert!(({ (*n.borrow()).calls } == 1));
    let cleaned: Value<i32> = Rc::new(RefCell::new(0));
    {
        let g: Value<Guard__lambda_at_lambda_as_field_cpp_45_13__> =
            Rc::new(RefCell::new(Guard__lambda_at_lambda_as_field_cpp_45_13__ {
                f: lambda!(
                    {
                        let cleaned: Ptr<i32> = cleaned.as_pointer();
                    },
                    || {
                        cleaned.with_mut(|__v| __v.postfix_inc());
                    }
                ),
            }));
        let _dtor_g =
            std::mem::DropGuard::new(g.clone(), |__p| Destructible::destroy(__p.as_pointer()));
        assert!(({ ((*cleaned.borrow()) == 0) }));
    }
    assert!(({ ((*cleaned.borrow()) == 1) }));
    let factor: Value<i32> = Rc::new(RefCell::new(3));
    let h: Value<Holder__lambda_at_lambda_as_field_cpp_51_12__> = Rc::new(RefCell::new(
        Holder__lambda_at_lambda_as_field_cpp_51_12__ {
            f: lambda!(
                {
                    let factor: Value<i32> = Rc::new(RefCell::new((*factor.borrow())));
                },
                |mut x: i32| -> i32 {
                    return (x * (*factor.borrow()));
                }
            ),
            calls: 0,
        },
    ));
    (*factor.borrow_mut()) = 100;
    assert!((({ Holder__lambda_at_lambda_as_field_cpp_51_12__::call(h.as_pointer(), 2,) }) == 6));
    assert!((({ Holder__lambda_at_lambda_as_field_cpp_51_12__::call(h.as_pointer(), 5,) }) == 15));
    assert!(({ (*h.borrow()).calls } == 2));
    let w: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(
        ({
            wrap_0({
                lambda!(
                    {
                        let factor: Value<i32> = Rc::new(RefCell::new((*factor.borrow())));
                    },
                    |mut x: i32| -> i32 {
                        return (x * (*factor.borrow()));
                    }
                )
            })
        }),
    ));
    (*factor.borrow_mut()) = 7;
    assert!(({ (({ (*w.borrow()).call(2,) }) == 201) }));
    let ww: Value<FnPtr<fn(i32) -> i32>> =
        Rc::new(RefCell::new(({ wrap_1({ (*w.borrow()).copy_from() }) })));
    assert!(({ (({ (*ww.borrow()).call(2,) }) == 202) }));
    object!(
        m,
        Moving__lambda_at_lambda_as_field_cpp_64_12__,
        (FnPtr<fn(i32) -> i32>,),
        (FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
            {
                return (x * 2);
            }
        }),)
    );
    object!(
        m2,
        Moving__lambda_at_lambda_as_field_cpp_64_12__,
        RvalueRef::bind(m.as_pointer())
    );
    assert!(({ (({ (*m2.borrow()).f.call(3,) }) == 6) }));
    assert!(({ (*m2.borrow()).moves } == 1));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = count_2.with(|_| ());
}
