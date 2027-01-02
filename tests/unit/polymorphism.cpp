#include <cassert>
#include <cstdlib>

class Animal {
public:
  virtual bool bark() const = 0;
};

class Dog : public Animal {
  bool bark() const override { return true; }
};

class Cat : public Animal {
  bool bark() const override { return false; }
  bool meow() const { return true; }
};

struct Parser {
  int value;

  [[noreturn]] void fail() const { std::exit(value); }
  [[noreturn]] static void fail_with(int code);

  int parse(int x) {
    if (x > 0) {
      return x;
    }
    fail();
  }

  int parse_static(int x) {
    if (x > 0) {
      return x;
    }
    fail_with(x);
  }
};

void Parser::fail_with(int code) { std::exit(code); }

// The return types of virtual methods and operators can't change.
struct Reporter {
  virtual ~Reporter() {}
  [[noreturn]] virtual void report(int code) = 0;
};

struct Exiter : Reporter {
  [[noreturn]] void report(int code) override { std::exit(code); }
};

static int parse_virtual(Reporter *reporter, int x) {
  if (x > 0) {
    return x;
  }
  reporter->report(x);
}

struct Fail {
  int offset;
  [[noreturn]] void operator()(int code) const { std::exit(code + offset); }
};

static int parse_operator(int x) {
  if (x > 0) {
    return x;
  }
  Fail fail{0};
  fail(x);
}

template <typename T> [[noreturn]] void fail_template(T code) {
  std::exit(static_cast<int>(code));
}

static int parse_template(int x) {
  if (x > 0) {
    return x;
  }
  fail_template(x);
}

static int parse_lambda(int x) {
  auto fail = [](int code) { std::exit(code); };
  if (x > 0) {
    return x;
  }
  fail(x);
  return 0;
}

int main() {
  Dog dog{};
  Animal *animal = &dog;
  bool eat1 = animal->bark();
  Cat cat{};
  animal = &cat;
  bool eat2 = animal->bark();
  assert(eat1 && !eat2);

  Parser parser{0};
  assert(parser.parse(1) == 1);
  assert(parser.parse_static(2) == 2);

  Exiter exiter;
  Reporter *reporter = &exiter;
  assert(parse_virtual(reporter, 3) == 3);
  assert(parse_operator(4) == 4);
  assert(parse_template(5) == 5);
  assert(parse_lambda(6) == 6);

  void (*fail)(int) = Parser::fail_with;
  assert(fail == Parser::fail_with);
  void (*other)(long) = fail_template<long>;
  assert(other != nullptr);

  // This exits with 0.
  parser.parse(0);
  return 1;
}
