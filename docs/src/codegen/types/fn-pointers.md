# Function Pointers

Given

```cpp
typedef int (*op_t)(int);

int inc(int x) { return x + 1; }

op_t pick() { return inc; }

int apply(op_t f) {
  if (f == nullptr) {
    return 0;
  }
  return f(10);
}
```

the unsafe model produces

```rust
pub unsafe fn inc_0(mut x: i32) -> i32 {
    return x + 1;
}
pub unsafe fn pick_1() -> Option<unsafe fn(i32) -> i32> {
    return Some(inc_0);
}
pub unsafe fn apply_2(mut f: Option<unsafe fn(i32) -> i32>) -> i32 {
    if f.is_none() {
        return 0;
    }
    return f.unwrap()(10);
}
```

and the refcount model produces

```rust
pub fn inc_0(x: i32) -> i32 {
    let x: Value<i32> = Rc::new(RefCell::new(x));
    return *x.borrow() + 1;
}
pub fn pick_1() -> FnPtr<fn(i32) -> i32> {
    return FnPtr::<fn(i32) -> i32>::new(inc_0);
}
pub fn apply_2(f: FnPtr<fn(i32) -> i32>) -> i32 {
    let f: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(f));
    if (*f.borrow()).is_null() {
        return 0;
    }
    return (*(*f.borrow()))(10);
}
```

## Unsafe model

A function pointer is `Option<unsafe fn(A) -> R>`: `Option` because it can be
null, `unsafe fn` because every translated function is `unsafe`. Naming a
function where a pointer is expected wraps it in `Some(...)`, the null pointer
is `None`, a null check is `is_none()`, and a call is `f.unwrap()(args)`.
Function pointers are `Copy` and compare with `==` on the function's address.

## Refcount model

A function pointer is [`FnPtr<fn(A) -> R>`](../../runtime/fn-ptr.md), built with
`FnPtr::<fn(A) -> R>::new(f)`. `FnPtr` dereferences to the function, so a call
is `(*f)(args)`; the null pointer is `FnPtr::null()` and the check is
`is_null()`. `FnPtr` is not `Copy`, so storing or passing one that already lives
in a variable clones it, and equality compares the address of the wrapped
function, so a pointer stays equal to itself after being cast.

A lambda is also an `FnPtr`, so a capture-less lambda assigned to a function
pointer is the lambda itself (see [Lambdas](./lambdas.md)).

## Functions that don't return

A `void` function declared `noreturn` is translated to one that returns `!`, so
the code after a call to it doesn't have to produce a value:

```cpp
[[noreturn]] void die(int code) { exit(code); }
```

```rust
pub fn die_0(mut code: i32) -> ! {
    libcc2rs::cpp2rust_exit((code));
}
```

If the function may return, which is undefined behavior, it panics instead.
Virtual methods and operators declared `noreturn` return `()`, like those that
they override or that implement the same trait.

Not returning is not part of the type of a function in C++, but `fn(i32) -> !`
and `fn(i32)` are unrelated types in Rust. Hence, a pointer to such a function
is converted to the type without `!`. The conversion keeps the address of the
function, by which pointers are compared:

```rust
// refcount
FnPtr::<fn(i32) -> !>::new(die_0).cast::<fn(i32)>()
// unsafe
Some(std::mem::transmute::<unsafe fn(i32) -> !, unsafe fn(i32)>(die_0))
```
