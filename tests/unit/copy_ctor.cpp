#include <cassert>
#include <utility>
#include <vector>

static int copies = 0;

struct Counted {
  int v;
  Counted(int v) : v(v) {}
  Counted(const Counted &o) : v(o.v) { ++copies; }
};

struct NonConst {
  int mark;
  NonConst() : mark(0) {}
  NonConst(NonConst &o) : mark(o.mark + 1) {}
  NonConst(const NonConst &o) : mark(o.mark + 10) {}
};

struct Ignored {
  int v;
  Ignored(int v) : v(v) {}
  Ignored(const Ignored &) : v(-1) { ++copies; }
};

struct Holder {
  Counted c;
  Counted arr[2];
};

template <class T> struct Box {
  T val;
  Box(T v) : val(std::move(v)) {}
  Box(const Box &o) : val(o.val) {}
  Box(Box &&) = default;
};

struct Owner {
  Box<int> box;
};

struct OutOfLine {
  int v;
  OutOfLine(int v) : v(v) {}
  OutOfLine(const OutOfLine &o);
};

OutOfLine::OutOfLine(const OutOfLine &o) : v(o.v + 100) { ++copies; }

struct Tracked {
  mutable int copied_from = 0;
  Tracked() = default;
  Tracked(const Tracked &o) { ++o.copied_from; }
  Tracked &operator=(const Tracked &o) {
    ++o.copied_from;
    return *this;
  }
};

static void touch(const Tracked *t) { ++t->copied_from; }

static int by_value(Counted c) { return c.v; }

static Counted make(int v) {
  Counted c(v);
  return std::move(c);
}

struct SelfPtr {
  SelfPtr *self;
  SelfPtr() : self(this) {}
  SelfPtr(const SelfPtr &) : self(this) {}
  SelfPtr(SelfPtr &&) : self(this) {}
};

struct EmptyBase {};

struct Derived : EmptyBase {
  Counted c;
  Derived() : c(20) {}
};

int main() {
  Counted a(1);
  Counted b(a);
  Counted c = a;
  Counted d{a};
  assert(copies == 3);
  assert(b.v == 1 && c.v == 1 && d.v == 1);

  assert(by_value(a) == 1);
  assert(copies == 4);

  Counted e = make(5);
  assert(e.v == 5);
  assert(copies == 5);

  Counted f = Counted(6);
  assert(f.v == 6);
  assert(copies == 5);

  const Counted g(7);
  Counted h = g;
  assert(h.v == 7);
  assert(copies == 6);

  Holder hold{Counted(8), {Counted(9), Counted(10)}};
  Holder hold2 = hold;
  assert(hold2.c.v == 8 && hold2.arr[0].v == 9 && hold2.arr[1].v == 10);
  assert(copies == 9);

  std::vector<Counted> vec;
  vec.push_back(a);
  assert(vec[0].v == 1);
  assert(copies == 10);

  Ignored i1(1);
  Ignored i2(i1);
  assert(i1.v == 1 && i2.v == -1);
  assert(copies == 11);

  Owner o{Box<int>(3)};
  Owner o2 = std::move(o);
  assert(o2.box.val == 3);

  OutOfLine ol1(5);
  OutOfLine ol2(ol1);
  assert(ol2.v == 105);
  assert(copies == 12);

  NonConst n;
  NonConst n1(n);
  const NonConst cn;
  NonConst n2(cn);
  assert(n1.mark == 1);
  assert(n2.mark == 10);

  Tracked t1;
  Tracked t2(t1);
  t2 = t1;
  assert(t1.copied_from == 2);
  const Tracked ct;
  Tracked t3(ct);
  touch(&ct);
  assert(ct.copied_from == 2);
  int before = copies;
  Derived der;
  Derived der2 = der;
  assert(der2.c.v == 20 && copies == before + 1);

  std::vector<Counted> range(vec.begin(), vec.end());
  assert(range[0].v == 1 && copies == before + 2);

  std::vector<SelfPtr> selfs;
  selfs.reserve(2);
  selfs.push_back(SelfPtr());
  SelfPtr self_src;
  selfs.push_back(self_src);
  assert(selfs[0].self == &selfs[0] && selfs[1].self == &selfs[1]);

  std::vector<Counted> temps;
  temps.reserve(1);
  temps.push_back(Counted(30));
  assert(temps[0].v == 30 && copies == before + 3);

  return 0;
}
