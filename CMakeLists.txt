cmake_minimum_required(VERSION 3.20)

set(CMAKE_CXX_STANDARD 23)
set(CMAKE_CXX_EXTENSIONS OFF)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

project(Cpp2Rust)

if (NOT CMAKE_BUILD_TYPE)
  set(CMAKE_BUILD_TYPE Debug)
endif()

if (MSVC)
  message(FATAL_ERROR "MSVC is not supported")
else()
  # Set up the flags for GCC/Clang
  set(CMAKE_CXX_FLAGS_RELEASE        "-O3 ${CMAKE_CXX_FLAGS_RELEASE}")
  set(CMAKE_CXX_FLAGS_DEBUG          "-g -Og ${CMAKE_CXX_FLAGS_DEBUG}")
  set(CMAKE_CXX_FLAGS_RELWITHDEBINFO "-O3 -g ${CMAKE_CXX_FLAGS_RELWITHDEBINFO}")
  set(CMAKE_CXX_FLAGS                "-Wall -Werror ${CMAKE_CXX_FLAGS}")

  # Sanitizers
  # set(CMAKE_CXX_FLAGS_DEBUG        "-fsanitize=address -fsanitize=undefined -fsanitize=leak ${CMAKE_CXX_FLAGS_DEBUG}")
  # set(CMAKE_EXE_LINKER_FLAGS_DEBUG "-fsanitize=address -fsanitize=undefined -fsanitize=leak ${CMAKE_EXE_LINKER_FLAGS_DEBUG}")
endif()

find_package(LLVM REQUIRED CONFIG)
find_package(Clang REQUIRED CONFIG)
message(STATUS "Found LLVM ${LLVM_PACKAGE_VERSION}")
message(STATUS "Using ClangConfig.cmake in: ${Clang_DIR}")

list(APPEND CMAKE_MODULE_PATH "${LLVM_CMAKE_DIR}")
list(APPEND CMAKE_MODULE_PATH "${CLANG_CMAKE_DIR}")
include(AddLLVM)
include(AddClang)

if (NOT CMAKE_CXX_COMPILER MATCHES "clang" AND NOT DEFINED ENV{CODEQL_EXTRACTOR_CPP_ROOT})
  set(CMAKE_CXX_COMPILER "${CLANG_CMAKE_DIR}/../../../bin/clang++")
endif()
if (CMAKE_CXX_COMPILER MATCHES "clang")
  # libstdc++ 15 asks for loops to be unrolled (#pragma GCC unroll in
  # std::find_if), which Clang warns about when it can't, depending on its
  # version and on inlining.
  set(CMAKE_CXX_FLAGS "-Wno-pass-failed ${CMAKE_CXX_FLAGS}")
endif()
# Exported for the testsuite, which builds the original programs with it
set(CPP2RUST_CXX_COMPILER "${CMAKE_CXX_COMPILER}" CACHE INTERNAL "")

message(STATUS "C++ flags: ${CMAKE_CXX_FLAGS}")
message(STATUS "Build type: ${CMAKE_BUILD_TYPE}")
message(STATUS "C Compiler: ${CMAKE_C_COMPILER}")
message(STATUS "C++ Compiler: ${CMAKE_CXX_COMPILER}")

execute_process(
  COMMAND ${CMAKE_CXX_COMPILER} --version
  OUTPUT_VARIABLE CLANG_OUTPUT
  OUTPUT_STRIP_TRAILING_WHITESPACE
)
message(STATUS ${CLANG_OUTPUT})

include(${CMAKE_CURRENT_SOURCE_DIR}/cmake/generate-buildconfig-py.cmake)
generate_buildconfig_py("${CMAKE_CURRENT_SOURCE_DIR}/tests/lit/lit")

include(${CMAKE_CURRENT_SOURCE_DIR}/cmake/rust-toolchain.cmake)
set(RUST_STAMP_FILE "${CMAKE_BINARY_DIR}/.rust-toolchain.stamp")

add_custom_command(
    OUTPUT "${RUST_STAMP_FILE}"
    COMMAND rustup toolchain install ${RUST_STABLE_VERSION} --component clippy --component rustfmt
    COMMAND rustup toolchain install ${RUST_NIGHTLY_VERSION} --component rustc-dev --component llvm-tools --component clippy --component rustfmt
    COMMAND rustup override set ${RUST_NIGHTLY_VERSION} --path ${PROJECT_SOURCE_DIR}/rule-preprocessor
    COMMAND ${CMAKE_COMMAND} -E touch "${RUST_STAMP_FILE}"
    DEPENDS "${CMAKE_CURRENT_SOURCE_DIR}/cmake/rust-toolchain.cmake"
    USES_TERMINAL
    VERBATIM
)

function(set_cargo_env var crate)
  set(_dir "${CMAKE_BINARY_DIR}/${crate}-target")
  set(${var} ${CMAKE_COMMAND} -E env
             CARGO_TARGET_DIR=${_dir}
             CARGO_RESOLVER_LOCKFILE_PATH=${_dir}/Cargo.lock
      PARENT_SCOPE)
endfunction()

set_cargo_env(CARGO_ENV_RULES rules)
set_cargo_env(CARGO_ENV_RULE_PREPROCESSOR rule-preprocessor)
set_cargo_env(CARGO_ENV_LIBCC2RS libcc2rs)
set_cargo_env(CARGO_ENV_LIBCC2RS_MACROS libcc2rs-macros)
set_cargo_env(CARGO_ENV_LIBC_DEP libc-dep)

add_subdirectory(cpp2rust)
add_subdirectory(libc-dep)
add_subdirectory(libcc2rs)
add_subdirectory(tests)

find_program(CLANG_FORMAT NAMES clang-format-22 clang-format)
find_program(RUFF NAMES ruff)

file(GLOB_RECURSE ALL_CXX_SOURCES
     cpp2rust/*.cpp cpp2rust/*.h rules/*.cpp rules/*.c rules/*.h tests/*.cpp tests/*.c)

file(GLOB_RECURSE RULE_RUST_SOURCES rules/*/*.rs)

set(PYTHON_SOURCES ${PROJECT_SOURCE_DIR}/tests/lit/lit/formats/Cpp2RustTest.py)

# `clippy --fix` downgrades -Dwarnings errors back to warnings, and manifest
# lints (e.g., unused dependencies) ignore it. Make cargo deny all warnings.
set(CLIPPY_ENV CARGO_BUILD_WARNINGS=deny)

add_custom_target("format"
                  COMMAND ${CLANG_FORMAT} -i ${ALL_CXX_SOURCES}
                  COMMAND cargo +${RUST_STABLE_VERSION} fmt --manifest-path ${PROJECT_SOURCE_DIR}/rules/Cargo.toml
                  COMMAND rustfmt +${RUST_STABLE_VERSION} --edition 2024 ${RULE_RUST_SOURCES}
                  COMMAND cargo +${RUST_NIGHTLY_VERSION} fmt --manifest-path ${PROJECT_SOURCE_DIR}/rule-preprocessor/Cargo.toml
                  COMMAND cargo +${RUST_STABLE_VERSION} fmt --manifest-path ${PROJECT_SOURCE_DIR}/libcc2rs/Cargo.toml
                  COMMAND cargo +${RUST_STABLE_VERSION} fmt --manifest-path ${PROJECT_SOURCE_DIR}/libcc2rs-macros/Cargo.toml
                  COMMAND ${CARGO_ENV_RULES} ${CLIPPY_ENV}
                          cargo +${RUST_STABLE_VERSION} clippy --release --fix --allow-dirty --allow-no-vcs --allow-staged --all-targets --all-features
                                --manifest-path ${PROJECT_SOURCE_DIR}/rules/Cargo.toml -- -Dwarnings
                  COMMAND ${CARGO_ENV_RULE_PREPROCESSOR} ${CLIPPY_ENV}
                          cargo +${RUST_NIGHTLY_VERSION} clippy --release --fix --allow-dirty --allow-no-vcs --allow-staged --all-targets --all-features
                                --manifest-path ${PROJECT_SOURCE_DIR}/rule-preprocessor/Cargo.toml -- -Dwarnings
                  COMMAND ${CARGO_ENV_LIBCC2RS} ${CLIPPY_ENV}
                          cargo +${RUST_STABLE_VERSION} clippy --release --fix --allow-dirty --allow-no-vcs --allow-staged --all-targets --all-features
                                --manifest-path ${PROJECT_SOURCE_DIR}/libcc2rs/Cargo.toml -- -Dwarnings
                  COMMAND ${CARGO_ENV_LIBCC2RS_MACROS} ${CLIPPY_ENV}
                          cargo +${RUST_STABLE_VERSION} clippy --release --fix --allow-dirty --allow-no-vcs --allow-staged --all-targets --all-features
                                --manifest-path ${PROJECT_SOURCE_DIR}/libcc2rs-macros/Cargo.toml -- -Dwarnings
                  COMMAND ${RUFF} --silent check --fix ${PYTHON_SOURCES}
                  COMMAND ${RUFF} --silent format ${PYTHON_SOURCES}
                  COMMAND npx prettier@3.9.8 --write ${PROJECT_SOURCE_DIR}/docs/src/**/*.md
                  DEPENDS "${RUST_STAMP_FILE}"
                  COMMENT "Running clang-format, cargo fmt, cargo clippy, ruff, and prettier on all source files"
                  VERBATIM
                  )

if (NOT LIT_FLAGS)
  set(LIT_FLAGS "-s;--show-xfail;-vv")
endif()

add_custom_target("check-libcc2rs"
                  COMMAND ${CARGO_ENV_LIBCC2RS}
                          cargo +${RUST_STABLE_VERSION} test
                  WORKING_DIRECTORY "${PROJECT_SOURCE_DIR}/libcc2rs"
                  DEPENDS "${RUST_STAMP_FILE}"
                  USES_TERMINAL
                 )

execute_process(
  COMMAND ${CMAKE_COMMAND} -E env RUSTUP_TOOLCHAIN=${RUST_NIGHTLY_VERSION}
          rustc --print host-tuple
  OUTPUT_VARIABLE RUST_HOST
  OUTPUT_STRIP_TRAILING_WHITESPACE
)
string(TOUPPER "${RUST_HOST}" RUST_HOST)
string(REPLACE "-" "_" RUST_HOST "${RUST_HOST}")

add_custom_target("check-libcc2rs-macros"
                  COMMAND ${CARGO_ENV_LIBCC2RS_MACROS}
                          CARGO_TARGET_${RUST_HOST}_RUSTFLAGS=-Zthreads=1
                          cargo +${RUST_STABLE_VERSION} test
                  WORKING_DIRECTORY "${PROJECT_SOURCE_DIR}/libcc2rs-macros"
                  DEPENDS "${RUST_STAMP_FILE}"
                  USES_TERMINAL
                 )

add_custom_target("check-unit"
                  COMMAND ${CMAKE_COMMAND} -E env
                          "CC=${CMAKE_C_COMPILER}"
                          "CXX=${CMAKE_CXX_COMPILER}"
                          "python3"
                          "${PROJECT_SOURCE_DIR}/tests/lit/lit.py"
                          ${LIT_FLAGS}
                          "${PROJECT_SOURCE_DIR}/tests/unit"
                          "${PROJECT_SOURCE_DIR}/tests/std"
                          "${PROJECT_SOURCE_DIR}/tests/ub"
                          "${PROJECT_SOURCE_DIR}/tests/multi-file"
                  DEPENDS cpp2rust libcc2rs
                  USES_TERMINAL
                 )

add_custom_target("check"
                  DEPENDS check-libcc2rs check-libcc2rs-macros check-unit
                 )

set(PREPROCESSOR_BIN "${CMAKE_BINARY_DIR}/rule-preprocessor-target/release/rule-preprocessor")
set(PREPROCESSOR_ARTIFACTS "${CMAKE_BINARY_DIR}/rule-preprocessor-target/artifacts.json")
set(RULES_LIB "${CMAKE_BINARY_DIR}/rules-target/release/librules.rlib")

file(GLOB_RECURSE rule_preprocessor_sources
     ${PROJECT_SOURCE_DIR}/rule-preprocessor/src/*.rs)

file(GLOB_RECURSE libcc2rs_sources CONFIGURE_DEPENDS
     ${PROJECT_SOURCE_DIR}/libcc2rs/src/*.rs
     ${PROJECT_SOURCE_DIR}/libcc2rs-macros/src/*.rs)
file(GLOB rule_shim_sources CONFIGURE_DEPENDS
     ${PROJECT_SOURCE_DIR}/rules/*/shim.rs)
list(APPEND libcc2rs_sources ${rule_shim_sources})
list(APPEND libcc2rs_sources
     ${PROJECT_SOURCE_DIR}/libcc2rs/Cargo.toml
     ${PROJECT_SOURCE_DIR}/libcc2rs-macros/Cargo.toml)

execute_process(
  COMMAND ${CMAKE_COMMAND} -E env RUSTUP_TOOLCHAIN=${RUST_NIGHTLY_VERSION}
          rustc --print sysroot
  OUTPUT_VARIABLE NIGHTLY_SYSROOT
  OUTPUT_STRIP_TRAILING_WHITESPACE
)

add_custom_command(
  OUTPUT ${RULES_LIB}
  COMMAND ${CARGO_ENV_RULES}
          cargo +${RUST_STABLE_VERSION} build --release
          --manifest-path "${PROJECT_SOURCE_DIR}/rules/Cargo.toml"
  DEPENDS "${PROJECT_SOURCE_DIR}/rules/build.rs"
          "${PROJECT_SOURCE_DIR}/rules/Cargo.toml"
          ${libcc2rs_sources}
          "${RUST_STAMP_FILE}"
  DEPFILE "${CMAKE_BINARY_DIR}/rules-target/release/librules.d"
  VERBATIM
)

add_custom_command(
  OUTPUT ${PREPROCESSOR_BIN} ${PREPROCESSOR_ARTIFACTS}
  COMMAND ${CARGO_ENV_RULE_PREPROCESSOR}
          cargo +${RUST_NIGHTLY_VERSION} build --release
          --message-format=json-render-diagnostics
          --manifest-path "${PROJECT_SOURCE_DIR}/rule-preprocessor/Cargo.toml"
          > ${PREPROCESSOR_ARTIFACTS}
  DEPENDS ${rule_preprocessor_sources}
          ${libcc2rs_sources}
          "${RUST_STAMP_FILE}"
  VERBATIM
)

file(GLOB rule_subdirs CONFIGURE_DEPENDS ${PROJECT_SOURCE_DIR}/rules/*)
file(GLOB rule_common_headers CONFIGURE_DEPENDS ${PROJECT_SOURCE_DIR}/rules/common/*.h)
file(GLOB rule_indexer_sources CONFIGURE_DEPENDS
     ${PROJECT_SOURCE_DIR}/cpp2rust/rule_preprocessing/*
     ${PROJECT_SOURCE_DIR}/cpp2rust/converter/rules/rules_loader.*
     ${PROJECT_SOURCE_DIR}/cpp2rust/converter/rules/decls.*)
set(_common_headers)
foreach(_header IN LISTS rule_common_headers)
  list(APPEND _common_headers --common-header=${_header})
endforeach()
set(rules_index_parts)
set(rules_index_parts_dir ${CMAKE_BINARY_DIR}/rules_index/parts)
set(RULES_IR_DIR "${CMAKE_BINARY_DIR}/rules")
set(rust_rules_ir_outputs)
foreach(_rule_dir IN LISTS rule_subdirs)
  file(GLOB _cpp_srcs ${_rule_dir}/src.c ${_rule_dir}/src.cpp ${_rule_dir}/src_*.cpp)
  if(NOT _cpp_srcs)
    continue()
  endif()
  file(GLOB _rule_headers ${_rule_dir}/*.h)
  get_filename_component(_rule_name ${_rule_dir} NAME)
  set(_part ${rules_index_parts_dir}/${_rule_name}.json)
  add_custom_command(
    OUTPUT ${_part}
    COMMAND ${CMAKE_COMMAND} -E make_directory ${rules_index_parts_dir}
    COMMAND $<TARGET_FILE:cpp-rule-indexer> --dir ${_rule_dir} -o ${_part}
    DEPENDS ${_cpp_srcs} ${_rule_headers} ${rule_common_headers} ${rule_indexer_sources}
    VERBATIM
  )
  list(APPEND rules_index_parts ${_part})

  set(_out_dir ${RULES_IR_DIR}/${_rule_name})
  set(_rust_srcs)
  set(_rust_out)
  if(EXISTS ${_rule_dir}/tgt_unsafe.rs)
    list(APPEND _rust_out ${_out_dir}/ir_unsafe.json)
    list(APPEND _rust_srcs ${_rule_dir}/tgt_unsafe.rs)
  endif()
  if(EXISTS ${_rule_dir}/tgt_refcount.rs)
    list(APPEND _rust_out ${_out_dir}/ir_refcount.json)
    list(APPEND _rust_srcs ${_rule_dir}/tgt_refcount.rs)
  endif()
  if(NOT _rust_srcs)
    continue()
  endif()
  add_custom_command(
    OUTPUT ${_rust_out}
    COMMAND ${CMAKE_COMMAND} -E make_directory ${_out_dir}
    COMMAND ${CARGO_ENV_RULE_PREPROCESSOR}
            RULE_PREPROCESSOR_ARTIFACTS=${PREPROCESSOR_ARTIFACTS}
            RUSTUP_TOOLCHAIN=${RUST_NIGHTLY_VERSION}
            LD_LIBRARY_PATH=${NIGHTLY_SYSROOT}/lib
            DYLD_LIBRARY_PATH=${NIGHTLY_SYSROOT}/lib
            ${PREPROCESSOR_BIN} ${_out_dir} ${_rule_dir}
    DEPENDS ${_rust_srcs} ${PREPROCESSOR_BIN} ${PREPROCESSOR_ARTIFACTS} ${RULES_LIB}
    VERBATIM
  )
  list(APPEND rust_rules_ir_outputs ${_rust_out})
endforeach()

set(requirements_dir ${PROJECT_SOURCE_DIR}/rules/requirements)
file(GLOB requirement_srcs CONFIGURE_DEPENDS ${requirements_dir}/*.cpp)
set(_part ${rules_index_parts_dir}/requirements.json)
add_custom_command(
  OUTPUT ${_part}
  COMMAND ${CMAKE_COMMAND} -E make_directory ${rules_index_parts_dir}
  COMMAND $<TARGET_FILE:cpp-rule-indexer> --requirements ${requirements_dir} -o ${_part}
  DEPENDS ${requirement_srcs} ${rule_indexer_sources}
  VERBATIM
)
list(APPEND rules_index_parts ${_part})

set(cpp_rules_index_outputs ${CMAKE_BINARY_DIR}/rules_index/c.json ${CMAKE_BINARY_DIR}/rules_index/cpp.json)
add_custom_command(
  OUTPUT ${cpp_rules_index_outputs}
  COMMAND $<TARGET_FILE:cpp-rule-indexer> ${_common_headers} -o ${CMAKE_BINARY_DIR}/rules_index ${rules_index_parts}
  DEPENDS ${rules_index_parts} ${rule_common_headers} ${rule_indexer_sources}
  VERBATIM
)

add_custom_target("index-cpp-rules" ALL DEPENDS ${cpp_rules_index_outputs})

add_custom_target("preprocess-rust-rules" ALL
                  DEPENDS ${rust_rules_ir_outputs})

set_property(DIRECTORY APPEND PROPERTY ADDITIONAL_CLEAN_FILES
  "${CMAKE_BINARY_DIR}/libcc2rs-target"
  "${CMAKE_BINARY_DIR}/libcc2rs-macros-target"
  "${CMAKE_BINARY_DIR}/libc-dep-target"
  "${CMAKE_BINARY_DIR}/rule-preprocessor-target"
  "${CMAKE_BINARY_DIR}/rules-target"
)
