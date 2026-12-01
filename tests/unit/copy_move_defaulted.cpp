#include <cassert>
#include <memory>
#include <string>
#include <utility>
#include <vector>

struct Inner {
  int x;
};

struct Explicit {
  int v;
  Inner inner;
  int arr[2];
  Explicit(int v) : v(v), inner{v * 10}, arr{v, v + 1} {}
  Explicit(const Explicit &) = default;
  Explicit(Explicit &&) = default;
  Explicit &operator=(const Explicit &) = default;
  Explicit &operator=(Explicit &&) = default;
  ~Explicit() {}
};

struct Implicit {
  int v;
  Inner inner;
  int arr[2];
};

struct DefaultCopyUserMove {
  int v;
  DefaultCopyUserMove(int v) : v(v) {}
  DefaultCopyUserMove(const DefaultCopyUserMove &) = default;
  DefaultCopyUserMove(DefaultCopyUserMove &&o) : v(o.v) { o.v = 0; }
  DefaultCopyUserMove &operator=(const DefaultCopyUserMove &) = default;
  DefaultCopyUserMove &operator=(DefaultCopyUserMove &&o) {
    v = o.v;
    o.v = 0;
    return *this;
  }
};

struct UserCopyDefaultMove {
  int v;
  UserCopyDefaultMove(int v) : v(v) {}
  UserCopyDefaultMove(const UserCopyDefaultMove &o) : v(o.v + 100) {}
  UserCopyDefaultMove(UserCopyDefaultMove &&) = default;
  UserCopyDefaultMove &operator=(const UserCopyDefaultMove &o) {
    v = o.v + 100;
    return *this;
  }
  UserCopyDefaultMove &operator=(UserCopyDefaultMove &&) = default;
};

struct Buffer {
  std::vector<int> data;
  std::vector<std::vector<int>> rows;
  int n;
  int arr[2];
  Buffer(int n) : data(n, n), n(n), arr{n, n + 1} { rows.push_back(data); }
  Buffer(const Buffer &) = delete;
  Buffer(Buffer &&) = default;
  Buffer &operator=(const Buffer &) = delete;
  Buffer &operator=(Buffer &&) = default;
};

struct Owner {
  std::vector<int> data;
  int n;
  int arr[2];
  std::unique_ptr<int> p;
};

struct Copyable {
  std::vector<int> data;
};

struct Holder {
  Inner inner;
  Explicit e;
  std::unique_ptr<int> p;
  Holder(int v) : inner{v}, e(v) {}
};

static bool same(const Explicit &a, const Explicit &b) {
  return a.v == b.v && a.inner.x == b.inner.x && a.arr[0] == b.arr[0] &&
         a.arr[1] == b.arr[1];
}

// Defaulted assignments run those of the fields in place, which see `this`.
struct SeesThis {
  SeesThis *self = nullptr;
  SeesThis &operator=(const SeesThis &) {
    self = this;
    return *this;
  }
  SeesThis &operator=(SeesThis &&) {
    self = this;
    return *this;
  }
};

struct HasSeesThis {
  SeesThis s;
  std::vector<int> v;
};

// A field of a class template whose move members are only used by the
// defaulted move members of the struct.
template <typename T> struct Counted {
  T v{};
  int moves = 0;
  Counted() = default;
  Counted(Counted &&o) : v(o.v), moves(o.moves + 1) {}
  Counted &operator=(Counted &&o) {
    v = o.v;
    moves = o.moves + 1;
    return *this;
  }
};

struct HasCounted {
  Counted<int> c;
  std::vector<int> w;
};

// Constructors that store `this` see the object at its final address, as
// objects are constructed in place.
struct CtorSeesThis {
  CtorSeesThis *self;
  int id = 0;
  CtorSeesThis() : self(this) {}
  CtorSeesThis(int id) : CtorSeesThis() { this->id = id; }
  CtorSeesThis(const CtorSeesThis &) : self(this) {}
  CtorSeesThis(CtorSeesThis &&) : self(this) {}
  CtorSeesThis &operator=(const CtorSeesThis &) { return *this; }
  CtorSeesThis &operator=(CtorSeesThis &&) { return *this; }
};

// Defaulted members, which run those of CtorSeesThis in place.
struct HasCtorSeesThis {
  CtorSeesThis x;
  std::vector<int> v;
};

struct InitsCtorSeesThis {
  CtorSeesThis x;
  CtorSeesThis y{2};
  InitsCtorSeesThis() : x(1) {}
};

// Constructors defaulted out of line, which are translated from their
// definitions.
struct OutOfLineDefaulted {
  CtorSeesThis x;
  int v = 1;
  OutOfLineDefaulted();
  OutOfLineDefaulted(const OutOfLineDefaulted &);
};
OutOfLineDefaulted::OutOfLineDefaulted() = default;
OutOfLineDefaulted::OutOfLineDefaulted(const OutOfLineDefaulted &) = default;

// Assignment operators defaulted out of line.
struct OutOfLineAssign {
  SeesThis s;
  int v = 1;
  std::vector<int> w;
  OutOfLineAssign &operator=(const OutOfLineAssign &);
  OutOfLineAssign &operator=(OutOfLineAssign &&);
};
OutOfLineAssign &OutOfLineAssign::operator=(const OutOfLineAssign &) = default;
OutOfLineAssign &OutOfLineAssign::operator=(OutOfLineAssign &&) = default;

int main() {
  Explicit a(1);
  Explicit b = a;
  Explicit c(a);
  Explicit d(std::move(a));
  assert(same(b, a) && same(c, a) && same(d, a));

  Explicit e(2), f(3);
  e = b;
  f = std::move(c);
  assert(same(e, b) && same(f, c));
  Explicit g(4);
  g = e = f;
  assert(same(g, f) && same(e, f));

  Implicit i{5, {50}, {5, 6}};
  Implicit j = i;
  Implicit k = std::move(i);
  assert(j.v == 5 && j.inner.x == 50 && j.arr[1] == 6);
  assert(i.v == 5 && k.v == 5);
  Implicit l{0, {0}, {0, 0}};
  l = j;
  assert(l.v == 5 && l.inner.x == 50 && l.arr[0] == 5);

  std::vector<Explicit> vec;
  vec.push_back(b);
  vec.push_back(Explicit(9));
  assert(vec[0].v == 1 && vec[1].v == 9);

  DefaultCopyUserMove m(7);
  DefaultCopyUserMove m1 = m;
  DefaultCopyUserMove m2 = std::move(m);
  assert(m1.v == 7 && m2.v == 7 && m.v == 0);
  DefaultCopyUserMove m3(1), m4(1);
  m3 = m1;
  m4 = std::move(m1);
  assert(m3.v == 7 && m4.v == 7 && m1.v == 0);

  UserCopyDefaultMove u(8);
  UserCopyDefaultMove u1 = u;
  UserCopyDefaultMove u2 = std::move(u);
  assert(u1.v == 108 && u2.v == 8 && u.v == 8);
  UserCopyDefaultMove u3(1), u4(1);
  u3 = u2;
  u4 = std::move(u2);
  assert(u3.v == 108 && u4.v == 8);

  Buffer p(3);
  Buffer q = std::move(p);
  assert(q.n == 3 && q.data.size() == 3 && q.data[2] == 3 && p.data.empty());
  Buffer r(1);
  r = std::move(q);
  assert(r.n == 3 && r.data.size() == 3 && r.arr[1] == 4 && q.data.empty());
  assert(r.rows.size() == 1 && r.rows[0].size() == 3 && q.rows.empty());
  std::vector<Buffer> bufs;
  bufs.push_back(std::move(r));
  bufs.emplace_back(std::move(bufs[0]));
  assert(bufs[1].n == 3 && bufs[1].data.size() == 3 && bufs[0].data.empty());

  Owner o1;
  o1.data.push_back(5);
  o1.n = 5;
  o1.arr[0] = 5;
  o1.arr[1] = 6;
  o1.p.reset(new int(7));
  Owner o2 = std::move(o1);
  assert(o2.n == 5 && o2.data.size() == 1 && o2.arr[1] == 6 && *o2.p == 7);
  assert(o1.data.empty() && o1.p.get() == nullptr);
  Owner o3;
  o3 = std::move(o2);
  assert(o3.n == 5 && o3.data[0] == 5 && o3.arr[0] == 5 && *o3.p == 7);
  assert(o2.data.empty() && o2.p.get() == nullptr);

  Copyable c1{{1, 2}};
  Copyable c2 = c1;
  Copyable c3 = std::move(c1);
  assert(c2.data.size() == 2 && c3.data.size() == 2);
  assert(c1.data.empty());
  Copyable c4;
  c4 = std::move(c3);
  assert(c4.data[1] == 2 && c3.data.empty());

  Holder h1(4);
  h1.p.reset(new int(9));
  Holder h2 = std::move(h1);
  assert(h2.inner.x == 4 && h2.e.v == 4 && *h2.p == 9 && h1.p.get() == nullptr);
  Holder h3(1);
  h3 = std::move(h2);
  assert(h3.inner.x == 4 && h3.e.arr[1] == 5 && *h3.p == 9 &&
         h2.p.get() == nullptr);
  HasSeesThis t1, t2, t3;
  t2 = std::move(t1);
  assert(t2.s.self == &t2.s);
  t3 = t2;
  assert(t3.s.self == &t3.s);
  HasCounted k1;
  HasCounted k2(std::move(k1));
  assert(k2.c.moves == 1);
  HasCounted k3;
  k3 = std::move(k2);
  assert(k3.c.moves == 2);
  {
    CtorSeesThis d;
    assert(d.self == &d);
    CtorSeesThis e(d);
    assert(e.self == &e);
    CtorSeesThis f(3);
    assert(f.self == &f && f.id == 3);
    HasCtorSeesThis h1;
    assert(h1.x.self == &h1.x);
    HasCtorSeesThis h2(h1);
    assert(h2.x.self == &h2.x);
    HasCtorSeesThis h3(std::move(h1));
    assert(h3.x.self == &h3.x);
    h2 = std::move(h3);
    assert(h2.x.self == &h2.x);
    h2 = h1;
    assert(h2.x.self == &h2.x);
    InitsCtorSeesThis i;
    assert(i.x.self == &i.x && i.x.id == 1);
    assert(i.y.self == &i.y && i.y.id == 2);
    CtorSeesThis *p = new CtorSeesThis(4);
    assert(p->self == p && p->id == 4);
    delete p;
    OutOfLineDefaulted o1;
    assert(o1.v == 1 && o1.x.self == &o1.x);
    o1.v = 2;
    OutOfLineDefaulted o2(o1);
    assert(o2.v == 2 && o2.x.self == &o2.x);
    OutOfLineAssign a1, a2, a3;
    a1.v = 3;
    a1.w.push_back(4);
    a2 = a1;
    assert(a2.v == 3 && a2.w.size() == 1 && a1.w.size() == 1);
    assert(a2.s.self == &a2.s);
    a3 = std::move(a2);
    assert(a3.v == 3 && a3.w.size() == 1 && a3.s.self == &a3.s);
    OutOfLineAssign &r = (a1 = a3);
    assert(&r == &a1);
  }
  return 0;
}
