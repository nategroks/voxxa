# Builds with the feature gpu-vulkan only: set CMAKE_PROJECT_INCLUDE to this file's full path.
# It stands in for ggml-portable.cmake, so it brings that file's setting along.
include("${CMAKE_CURRENT_LIST_DIR}/ggml-portable.cmake")

# whisper.cpp 1.7.1 counts its backends for a log line at every model load, and the count starts
# Vulkan even when the model goes on the processor; with no driver that ends the whole program.
# Nothing else uses the count, so it goes. whisper-rs-sys builds a copy of the source, changed here.
# The name added at the end proves to voxxa's build.rs that this file, with its check below, was used.
set(voxxa_file "${CMAKE_SOURCE_DIR}/src/whisper.cpp")
file(READ "${voxxa_file}" voxxa_text)
string(REPLACE "ggml_backend_reg_count()" "(size_t) 0 /* voxxa */" voxxa_new "${voxxa_text}")
if(NOT voxxa_new STREQUAL voxxa_text)
  file(WRITE "${voxxa_file}"
       "${voxxa_new}\nextern \"C\" { int voxxa_run_cargo_clean_release_p_whisper_rs_sys = 1; }\n")
elseif(NOT voxxa_text MATCHES "/\\* voxxa \\*/")
  message(FATAL_ERROR "gpu-vulkan.cmake: whisper.cpp changed; check where it starts Vulkan")
endif()

# A PC whose card cannot run a model falls back to the processor, where an unoptimised whisper.cpp
# is far too slow to follow singing. scripts/dev/msvc-release-flags.ps1 sets the flags.
# The processor's work is in C files, the rest in C++: both need them.
if(MSVC AND CMAKE_BUILD_TYPE STREQUAL "Release" AND NOT
   (CMAKE_C_FLAGS_RELEASE MATCHES "[-/]O2" AND CMAKE_CXX_FLAGS_RELEASE MATCHES "[-/]O2"))
  message(FATAL_ERROR "gpu-vulkan.cmake: no -O2; run scripts/dev/msvc-release-flags.ps1 first")
endif()
