#include <assert.h>
#include <memory>
#include <string>

struct SafePointer {
  std::unique_ptr<int> ptr;
  void inc() { ++*ptr; }
};

struct Pair {
  int x, y;
  void inc(int k);
};

void Pair::inc(int k) {
  x += k;
  y += k;
}

void DoStuffWithSafePointer(std::unique_ptr<SafePointer> &safe_ptr) {
  std::unique_ptr<int> x1 = std::make_unique<int>(0);
  std::unique_ptr<int> x2 = std::make_unique<int>(0);
  *x2 = 1;
  x1 = std::move(x2);
  int *raw_ptr1 = &*x1;
  ++*raw_ptr1;
  (*safe_ptr).ptr = std::move(x1);
  (*safe_ptr).inc();
  (*safe_ptr).inc();
  std::unique_ptr<int> x3 = std::make_unique<int>(10);
  std::unique_ptr<int> x4 = std::make_unique<int>(20);
  *x3 = *x3 + *x4;
  x4 = std::move(x3);
  int *raw_ptr2 = &*x4;
  *raw_ptr2 += 1;
  std::unique_ptr<Pair> pair = std::make_unique<Pair>(Pair{*raw_ptr2, 5});
  (*pair).inc(10);
  *(*safe_ptr).ptr = *(*safe_ptr).ptr + (*pair).x + (*pair).y;
}

int Consume(std::unique_ptr<SafePointer> safe_ptr) {
  auto x(std::move(safe_ptr));
  std::unique_ptr<Pair> p(new Pair());
  return *(*x).ptr + p->x;
}

void RndStuff() {
  std::unique_ptr<int[]> x1;
  std::unique_ptr<int[]> x2(new int[100]);
  for (int i = 0; i < 100; ++i)
    x2[i] = 1;
  x2.reset(new int[200]);
  for (int i = 0; i < 200; ++i)
    x2[i] = 2;
  int *p2 = x2.get();
  for (int i = 0; i < 200; ++i)
    assert(p2[i] == 2);
  std::unique_ptr<Pair[]> x3 = std::make_unique<Pair[]>(10);
  for (int i = 0; i < 10; ++i)
    x3[i] = Pair{1, 2};
  Pair *p3_0 = x3.get();
  for (int i = 0; i < 10; ++i) {
    assert(p3_0[i].x == 1);
    assert(p3_0[i].y == 2);
    x3[i].inc(10);
    assert(p3_0[i].x == 11);
    assert(p3_0[i].y == 12);
  }
  x3.reset(new Pair[50]);
  for (int i = 0; i < 50; ++i)
    x3[i] = Pair{-1, -2};
  Pair *p3_1 = x3.get();
  assert(p3_0 != p3_1);
  for (int i = 0; i < 50; ++i) {
    assert(p3_1[i].x == -1);
    assert(p3_1[i].y == -2);
    x3[i].inc(-10);
    assert(p3_1[i].x == -11);
    assert(p3_1[i].y == -12);
  }
}

void unique_ptr_that_wraps_container() {
  auto v = std::make_unique<std::string[]>(2);
  assert(v[0].size() == 0);
  assert(v[1].size() == 0);
}

struct Point {
  int x;
  long y;
  Point(int a, int b) : x(a), y(b) {}
};

struct SelfPointer {
  SelfPointer *self;
  SelfPointer(int) : self(this) {}
};

struct Incremented {
  int n;
  Incremented(int a) : n(a) { ++n; }
};

struct MoveCounter {
  int moves;
  MoveCounter(int a) : moves(a) {}
  MoveCounter(MoveCounter &&o) : moves(o.moves + 1) {}
};

struct DestroyCounter {
  int *target;
  DestroyCounter(int *p) : target(p) {}
  ~DestroyCounter() { ++*target; }
};

struct Text {
  bool constant;
  Text(char *s) { constant = s == nullptr; }
  Text(const char *s) { constant = s != nullptr; }
};

// Only simple constructors may run before the object is allocated.
void make_unique_constructors() {
  int k = 5;
  auto simple = std::make_unique<Point>(3, 4);
  auto lvalues = std::make_unique<Point>(k, k);
  auto copy = std::make_unique<Point>(*simple);
  assert(simple->x == 3 && simple->y == 4);
  assert(lvalues->x == 5 && lvalues->y == 5);
  assert(copy->x == 3 && copy->y == 4);

  // The constructor reads k after it is incremented.
  auto reads_last = std::make_unique<Point>(k, k++);
  assert(reads_last->x == 6 && reads_last->y == 5);

  auto self = std::make_unique<SelfPointer>(1);
  assert(self->self == self.get());
  auto body = std::make_unique<Incremented>(1);
  assert(body->n == 2);
  auto in_place = std::make_unique<MoveCounter>(0);
  auto moved = std::make_unique<MoveCounter>(MoveCounter(0));
  assert(in_place->moves == 0 && moved->moves == 1);

  char buffer[2] = "a";
  char *text = buffer;
  const char *constant_text = buffer;
  assert(!std::make_unique<Text>(text)->constant);
  assert(std::make_unique<Text>(constant_text)->constant);

  // An argument of type size_t is not the size of an array.
  std::size_t size = 6;
  auto from_size = std::make_unique<Point>(size, size);
  auto moves = std::make_unique<MoveCounter>(size);
  auto scalar = std::make_unique<std::size_t>(size);
  auto array = std::make_unique<int[]>(size);
  assert(from_size->y == 6 && moves->moves == 6 && *scalar == 6);
  assert(array[size - 1] == 0);

  int destroyed = 0;
  auto counter = std::make_unique<DestroyCounter>(&destroyed);
  assert(destroyed == 0 && counter->target == &destroyed);
}

int main() {
  std::unique_ptr<int> x = std::make_unique<int>(0);
  std::unique_ptr<SafePointer> safe_ptr =
      std::make_unique<SafePointer>(SafePointer{std::move(x)});
  DoStuffWithSafePointer(safe_ptr);
  assert(Consume(std::move(safe_ptr)) == 60);

  std::unique_ptr<int> p(new int(1));
  p.reset(new int(2));
  assert(*p == 2);
  p.reset();
  assert(p == nullptr);

  unique_ptr_that_wraps_container();
  make_unique_constructors();

  return 0;
}
