// ADDITIONAL_COMPILE_FLAGS: -std=c++17
#include <cassert>
#include <cstdint>
#include <cstdio>
#include <string>

std::string counted_string(int &calls) {
  ++calls;
  return "hello";
}

std::string &counted_ref(std::string &s, int &calls) {
  ++calls;
  return s;
}

int main() {
  std::string empty;
  assert(empty.length() == 0);
  std::string s1 = "hello";
  assert(s1.length() == 5);
  assert(s1.size() == s1.length());
  assert(s1[0] == 'h');
  assert(s1[1] == 'e');
  assert(s1[2] == 'l');
  assert(s1[3] == 'l');
  assert(s1[4] == 'o');
  assert(s1 == "hello");
  assert(s1 != "world");
  assert(!(s1 != "hello"));
  const char *p1 = s1.data();
  assert(p1[0] == 'h');
  assert(p1[1] == 'e');
  assert(p1[2] == 'l');
  assert(p1[3] == 'l');
  assert(p1[4] == 'o');
  std::string s2(10, 'a');
  const char *p2 = s2.data();
  for (unsigned i = 0; i < s2.size(); ++i)
    assert(p2[i] == 'a' && s2[i] == 'a');
  assert(s2.length() == 10);
  assert(s2.size() == s2.length());
  s2[0] = 'b';
  s2[1] = 'c';
  assert(s2[0] == 'b');
  assert(s2[1] == 'c');
  for (unsigned i = 2; i < s2.size(); ++i)
    assert(p2[i] == 'a' && s2[i] == 'a');
  std::string s3 = s2.substr(2, 5);
  assert(s3.length() == 5);
  assert(s3.size() == s3.length());
  const char *p3 = s3.data();
  for (unsigned i = 0; i < s3.size(); ++i)
    assert(p3[i] == s3[i]);
  std::string s4 = s1.substr(1, s1.find_last_of("l"));
  assert(s4.length() == 3);
  assert(s4.size() == s4.length());
  const char *p4 = s4.data();
  for (unsigned i = 0; i < s4.size(); ++i)
    assert(p4[i] == s4[i]);
  std::string s5 = s1 + ", world";
  assert(s5.length() == 12);
  assert(s5.size() == s5.length());
  const char *p5 = s5.data();
  for (unsigned i = 0; i < s5.size(); ++i)
    assert(p5[i] == s5[i]);
  char arr[] = {'b', 'a', 'r', ' ', 'f', 'o', 'o'};
  std::string string(arr, 3);
  assert(string.size() == 3);
  assert(string[0] == 'b');
  assert(string[1] == 'a');
  assert(string[2] == 'r');
  assert(string == "bar");
  string.resize(3);
  assert(string.size() == 3);
  assert(string[0] == 'b');
  assert(string[1] == 'a');
  assert(string[2] == 'r');
  assert(string == "bar");
  string.resize(5);
  assert(string.size() == 5);
  assert(string[0] == 'b');
  assert(string[1] == 'a');
  assert(string[2] == 'r');
  assert(string[3] == 0);
  assert(string[4] == 0);
  string[3] = 'a';
  string[4] = 'b';
  assert(string[3] == 'a');
  assert(string[4] == 'b');
  string[3] = 0;
  string[4] = 0;
  string.resize(4);
  assert(string.size() == 4);
  assert(string[0] == 'b');
  assert(string[1] == 'a');
  assert(string[2] == 'r');
  assert(string[3] == 0);
  std::string result = string + " foo";
  assert(result.size() == 8);
  assert(result[0] == 'b');
  assert(result[1] == 'a');
  assert(result[2] == 'r');
  assert(result[3] == 0);
  assert(result[4] == ' ');
  assert(result[5] == 'f');
  assert(result[6] == 'o');
  assert(result[7] == 'o');
  std::string substr_0 = result.substr(5, 3);
  assert(substr_0.size() == 3);
  assert(substr_0[0] == 'f');
  assert(substr_0[1] == 'o');
  assert(substr_0[2] == 'o');
  std::string substr_1 = result.substr(0, 5);
  assert(substr_1.size() == 5);
  assert(substr_1[0] == 'b');
  assert(substr_1[1] == 'a');
  assert(substr_1[2] == 'r');
  assert(substr_1[3] == 0);
  assert(substr_1[4] == ' ');
  std::string substr_2 = result.substr(0, 15);
  assert(substr_2.size() == 8);
  assert(substr_2[0] == 'b');
  assert(substr_2[1] == 'a');
  assert(substr_2[2] == 'r');
  assert(substr_2[3] == 0);
  assert(substr_2[4] == ' ');
  assert(substr_2[5] == 'f');
  assert(substr_2[6] == 'o');
  assert(substr_2[7] == 'o');
  auto pos = result.find_last_of("b");
  assert(pos == 0);
  pos = result.find_last_of("f");
  assert(pos == 5);
  pos = result.find_last_of("o");
  assert(pos == 7);
  pos = result.find_last_of("x");
  assert(pos == -1ul);
  std::string bytes = "a\xe9";
  assert(bytes.find_last_of("\xe9") == 1);
  assert(bytes.find_last_of("\xc3") == -1ul);
  pos = result.find("f");
  assert(pos == 5);
  pos = result.find("oo");
  assert(pos == 6);
  pos = result.find("x");
  assert(pos == -1ul);
  std::string string_to_cast = "cast";
  [[maybe_unused]] std::uint8_t *output_data =
      reinterpret_cast<std::uint8_t *>(&string_to_cast[0]);
  assert(*output_data == 'c');
  assert(output_data[1] == 'a');
  assert(output_data[2] == 's');
  assert(output_data[3] == 't');
  std::string::difference_type diff = -3;
  assert(diff < 0);
  diff += 6;
  assert(diff == 3);

  std::size_t substr_pos = 1;
  auto once = s1.substr(substr_pos++, 2);
  printf("position: %s %zu\n", once.c_str(), substr_pos);
  std::size_t substr_count = 2;
  once = s1.substr(1, substr_count++);
  printf("count: %s %zu\n", once.c_str(), substr_count);
  int receiver_calls = 0;
  once = counted_string(receiver_calls).substr(1, 2);
  printf("receiver: %s %d\n", once.c_str(), receiver_calls);
  int ref_calls = 0;
  std::string target = "ab";
  counted_ref(target, ref_calls).resize(1);
  counted_ref(target, ref_calls).at(0) = 'A';
  printf("reference receiver: %s %d\n", target.c_str(), ref_calls);
  printf("copy: %s\n", std::string(target).c_str());
  std::string targets[2] = {"cd", "ef"};
  int target_index = 0;
  targets[target_index++].resize(1);
  printf("element receiver: %s %s %d\n", targets[0].c_str(), targets[1].c_str(),
         target_index);
  std::string chained;
  (chained = target).append("bc", 2).replace(0, 1, "X", 1);
  assert(chained == "Xbc" && target == "A");
  (chained = std::move(once)).append("!", 1);
  assert(chained == "el!");
  std::string self = "ab";
  std::string *self_ptr = &self;
  self.append(2, self[0]);
  self_ptr->append(1, (*self_ptr)[1]);
  assert(self == "abaab");
  self_ptr->append(1, 'c').append(1, 'd');
  std::string &self_ref = self.append(1, 'e');
  self_ref.append(1, 'f');
  assert(self == "abaabcdef");
  std::string local = "x";
  local.append(1, local[0]).append(1, 'y');
  local = local;
  assert(local == "xxy");
  std::string pushed = "a";
  pushed.push_back('b');
  pushed.push_back(pushed[0]);
  std::string *pushed_ptr = &pushed;
  pushed_ptr->push_back('c');
  pushed_ptr->push_back((*pushed_ptr)[1]);
  std::string &pushed_ref = pushed;
  pushed_ref.push_back('d');
  assert(pushed == "abacbd" && pushed.size() == 6);

  // FIXME
  auto t0 = s1.length();
  auto t1 = t0 + *p1;
  auto t2 = t1 + s2.length();
  auto t3 = t2 + s3.size();
  auto t4 = t3 + s4.size();
  assert(t4 + s5.size() == 139);

  assert(std::to_string(-42) == "-42");
  assert(std::to_string(-9223372036854775807L - 1) == "-9223372036854775808");
  assert(std::to_string(1LL << 40) == "1099511627776");
  assert(std::to_string(4294967295u) == "4294967295");
  assert(std::to_string(18446744073709551615ul) == "18446744073709551615");
  assert(std::to_string(0ull) == "0");
  assert(std::to_string(1.5f) == "1.500000");
  assert(std::to_string(-0.25) == "-0.250000");
  std::string label = std::to_string(t0);
  assert(label == "5");
  int five = (int)t0;
  unsigned bits = 0xfffffff0u;
  assert(std::to_string(-five) == "-5" && std::to_string(~bits) == "15");
  return 0;
  // return s1.length() + *p1 + s2.length() + s3.size() + s4.size() + s5.size();
}
