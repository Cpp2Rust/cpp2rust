file(GLOB_RECURSE CORE_SOURCES "*.cpp")
file(GLOB RULE_PREPROCESSING_SOURCES "rule_preprocessing/*.cpp")
list(REMOVE_ITEM CORE_SOURCES
    "${CMAKE_CURRENT_SOURCE_DIR}/cpp2rust.cpp"
    ${RULE_PREPROCESSING_SOURCES}
)

add_library(cpp2rust_core STATIC ${CORE_SOURCES})
llvm_update_compile_flags(cpp2rust_core)

target_link_libraries(cpp2rust_core PUBLIC
    clang-cpp
)
target_include_directories(cpp2rust_core PUBLIC ${CMAKE_CURRENT_SOURCE_DIR})
target_include_directories(cpp2rust_core SYSTEM PUBLIC ${CLANG_INCLUDE_DIRS} ${LLVM_INCLUDE_DIRS})
separate_arguments(LLVM_DEFINITIONS_LIST NATIVE_COMMAND "${LLVM_DEFINITIONS}")
target_compile_definitions(cpp2rust_core PUBLIC ${LLVM_DEFINITIONS_LIST})
target_compile_definitions(cpp2rust_core PUBLIC "-DCLANG_C_COMPILER=\"${CMAKE_C_COMPILER}\"")
target_compile_definitions(cpp2rust_core PUBLIC "-DCLANG_CXX_COMPILER=\"${CMAKE_CXX_COMPILER}\"")
target_compile_definitions(cpp2rust_core PUBLIC "-DCLANG_RESOURCE_DIR=\"${LLVM_LIBRARY_DIR}/clang/${LLVM_VERSION_MAJOR}\"")
target_compile_definitions(cpp2rust_core PUBLIC "-DCOMPAT_INCLUDE_DIR=\"${CMAKE_CURRENT_SOURCE_DIR}/compat\"")
target_compile_definitions(cpp2rust_core PUBLIC "-DRULES_SRC_DIR=\"${PROJECT_SOURCE_DIR}/rules\"")
target_compile_definitions(cpp2rust_core PUBLIC "-DRULES_INDEX_DIR=\"${CMAKE_BINARY_DIR}/rules_index\"")
target_compile_definitions(cpp2rust_core PUBLIC "-DRULES_IR_DIR=\"${CMAKE_BINARY_DIR}/rules\"")
target_compile_definitions(cpp2rust_core PUBLIC "-DRUST_STABLE_VERSION=\"${RUST_STABLE_VERSION}\"")

# We must use the same C++ standard library as LLVM was built with, which may not
# be Clang's default. This doesn't affect the library used by the translated code.
get_target_property(CLANG_CPP_LIB clang-cpp LOCATION)
file(STRINGS "${CLANG_CPP_LIB}" LLVM_USES_LIBSTDCXX REGEX "St7__cxx11" LIMIT_COUNT 1)
if (LLVM_USES_LIBSTDCXX AND CMAKE_CXX_COMPILER MATCHES "clang")
  target_compile_options(cpp2rust_core PUBLIC -stdlib=libstdc++)
  target_link_options(cpp2rust_core PUBLIC -stdlib=libstdc++)
endif()

if (APPLE)
  execute_process(
    COMMAND xcrun --show-sdk-path
    OUTPUT_VARIABLE MACOS_SDK_PATH
    OUTPUT_STRIP_TRAILING_WHITESPACE
  )
  target_compile_definitions(cpp2rust_core PUBLIC "-DMACOS_SDK_PATH=\"${MACOS_SDK_PATH}\"")
endif()

llvm_map_components_to_libnames(llvm_libs support)
target_link_libraries(cpp2rust_core PUBLIC ${llvm_libs})

add_clang_executable(cpp2rust PARTIAL_SOURCES_INTENDED cpp2rust.cpp)
target_link_libraries(cpp2rust PRIVATE cpp2rust_core)

add_clang_executable(cpp-rule-indexer PARTIAL_SOURCES_INTENDED
    rule_preprocessing/cpp_rule_indexer.cpp)
target_link_libraries(cpp-rule-indexer PRIVATE cpp2rust_core)
