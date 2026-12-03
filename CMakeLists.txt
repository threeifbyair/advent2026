# Specify minimum CMake version required
cmake_minimum_required(VERSION 3.30.0 FATAL_ERROR)

# Locate a Clang + libc++ recent enough for C++23 modules and `import std`.
# This needs to work on a Mac (Homebrew) or Ubuntu (apt.llvm.org packages,
# or Linuxbrew) for any user, so nothing here is an absolute machine- or
# user-specific path -- everything is discovered at configure time.
find_program(CPP2_HOMEBREW_EXECUTABLE brew)
set(CPP2_LLVM_PREFIX "")
if(CPP2_HOMEBREW_EXECUTABLE)
    execute_process(
        COMMAND "${CPP2_HOMEBREW_EXECUTABLE}" --prefix llvm
        OUTPUT_VARIABLE CPP2_LLVM_PREFIX
        OUTPUT_STRIP_TRAILING_WHITESPACE
        ERROR_QUIET
    )
endif()

# Homebrew's `libc++` lives in a non-default `lib/c++` directory, so plain
# Clang's `-print-file-name=libc++.modules.json` probe (which is how CMake
# locates `import std` support, with no extra flags) can't find it there.
# Record the directory so we can point things at it directly below. Distro
# packages (e.g. Ubuntu's /usr/lib/llvm-*) use the standard per-target
# library layout, so they don't need this.
set(CPP2_LIBCXX_DIR "")

if(CPP2_LLVM_PREFIX AND EXISTS "${CPP2_LLVM_PREFIX}/bin/clang++")
    set(CMAKE_C_COMPILER "${CPP2_LLVM_PREFIX}/bin/clang")
    set(CMAKE_CXX_COMPILER "${CPP2_LLVM_PREFIX}/bin/clang++")
    if(EXISTS "${CPP2_LLVM_PREFIX}/lib/c++/libc++.modules.json")
        set(CPP2_LIBCXX_DIR "${CPP2_LLVM_PREFIX}/lib/c++")
    endif()
else()
    # No Homebrew LLVM: fall back to distro-packaged LLVM under
    # /usr/lib/llvm-<N> (how Ubuntu and apt.llvm.org ship it), preferring
    # the newest version installed.
    file(GLOB CPP2_DISTRO_LLVM_DIRS "/usr/lib/llvm-*")
    list(SORT CPP2_DISTRO_LLVM_DIRS COMPARE NATURAL ORDER DESCENDING)
    foreach(_cpp2_llvm_dir ${CPP2_DISTRO_LLVM_DIRS})
        if(EXISTS "${_cpp2_llvm_dir}/bin/clang++")
            set(CMAKE_C_COMPILER "${_cpp2_llvm_dir}/bin/clang")
            set(CMAKE_CXX_COMPILER "${_cpp2_llvm_dir}/bin/clang++")
            break()
        endif()
    endforeach()
endif()

if(NOT CMAKE_CXX_COMPILER)
    message(WARNING "Could not find a Homebrew or apt.llvm.org Clang install; "
                     "falling back to CMake's default compiler. C++23 "
                     "'import std' modules may not work with it.")
endif()

set(CMAKE_CXX_STANDARD_LIBRARY libc++)

# Enables the Standard module support. This needs to be done
# before selecting the languages.
set(CMAKE_EXPERIMENTAL_CXX_IMPORT_STD "0e5b6991-d74f-4b3d-a41c-cf096e0b2508")
set(CMAKE_CXX_MODULE_STD ON)
if(CPP2_LIBCXX_DIR)
    set(CMAKE_CXX_STDLIB_MODULES_JSON "${CPP2_LIBCXX_DIR}/libc++.modules.json")
endif()
set(CMAKE_CXX_EXTENSIONS ON)
set(CMAKE_CXX_FLAGS "${CMAKE_CXX_FLAGS} -Wall -Werror -stdlib=libc++")
if(CPP2_LIBCXX_DIR)
    set(CMAKE_CXX_FLAGS "${CMAKE_CXX_FLAGS} -B${CPP2_LIBCXX_DIR}")
    set(CMAKE_EXE_LINKER_FLAGS "${CMAKE_EXE_LINKER_FLAGS} -L${CPP2_LIBCXX_DIR}")
endif()

# Set C++ standard (e.g., C++17)
set(CMAKE_CXX_STANDARD 23)
set(CMAKE_CXX_STANDARD_REQUIRED True)

# Specify the custom language compiler (hypothetical)
find_program(CPP2_COMPILER_DEFAULT NAMES cppfront cppfront.exe)
set(CPP2_COMPILER "${CPP2_COMPILER_DEFAULT}" CACHE FILEPATH "Path to the cppfront (cpp2) compiler")
set(CPP2_FLAGS -import-std -import-cpp2-util)              # Any specific flags for the custom language

# Specify the build rules for cpp2 files
function(add_cpp2_file target cpp2_file is_module)
    # Define the output object file
    set(output_file "${CMAKE_CURRENT_BINARY_DIR}/${cpp2_file}.cpp")

    # Add a custom command to compile the .cpp2 file
    add_custom_command(
        OUTPUT ${output_file}
        COMMAND ${CPP2_COMPILER} ${CPP2_FLAGS} ${CMAKE_CURRENT_SOURCE_DIR}/${cpp2_file} -o ${output_file}
        DEPENDS ${cpp2_file}
        COMMENT "Compiling ${cpp2_file} with ${CPP2_COMPILER}"
    )

    # Custom target names are global across the whole project, so basing the
    # name on just the filename (e.g. "day1.cpp2") would collide if two
    # directories each have a file with that name. Derive it from the full
    # source path instead, sanitized since target names can't contain slashes.
    string(REPLACE "/" "_" cpp2_target_name "${CMAKE_CURRENT_SOURCE_DIR}/${cpp2_file}")
    set(cpp2_target_name "cpp2_to_cpp_target_${cpp2_target_name}")

    add_custom_target(${cpp2_target_name}
        DEPENDS ${output_file}
    )
    add_dependencies(${target} ${cpp2_target_name})

    # Add the output object file to the target
    if(is_module)
        # Use the top-level build dir (not CMAKE_CURRENT_BINARY_DIR) as the
        # shared base dir for every call, regardless of which subdirectory's
        # CMakeLists.txt invoked this function. FILE_SET CXX_MODULES merges
        # all calls for a target into one file set, and CMake rejects it if
        # any two calls' BASE_DIRS are subdirectories of each other -- which
        # happens as soon as a nested add_subdirectory() (e.g. aoc2024/) also
        # calls this with its own CMAKE_CURRENT_BINARY_DIR.
        target_sources(${target} PRIVATE FILE_SET CXX_MODULES BASE_DIRS ${CMAKE_BINARY_DIR} FILES ${output_file})
    else()
        target_sources(${target} PRIVATE ${output_file})
    endif()
endfunction()

# Specify the build types
set(CMAKE_CONFIGURATION_TYPES "Debug;Release" CACHE STRING "" FORCE)

# Set the default build type if not specified
if(NOT CMAKE_BUILD_TYPE)
    set(CMAKE_BUILD_TYPE Debug CACHE STRING "Choose the type of build (Debug or Release)" FORCE)
endif()

# Set compiler flags for different build types
set(CMAKE_CXX_FLAGS_DEBUG "-g")
set(CMAKE_CXX_FLAGS_RELEASE "-O3 -DNDEBUG")

cmake_policy(SET CMP0167 NEW)

# Same story as Clang above: on Homebrew, find Boost's CMake config under
# its (version-numbered) prefix. Elsewhere -- e.g. Ubuntu's libboost-dev
# packages -- leave Boost_DIR unset and let find_package's normal search
# of standard system prefixes do its thing.
if(CPP2_HOMEBREW_EXECUTABLE)
    execute_process(
        COMMAND "${CPP2_HOMEBREW_EXECUTABLE}" --prefix boost
        OUTPUT_VARIABLE CPP2_BOOST_PREFIX
        OUTPUT_STRIP_TRAILING_WHITESPACE
        ERROR_QUIET
    )
    if(CPP2_BOOST_PREFIX)
        file(GLOB CPP2_BOOST_CMAKE_DIRS "${CPP2_BOOST_PREFIX}/lib/cmake/Boost-*")
        if(CPP2_BOOST_CMAKE_DIRS)
            list(GET CPP2_BOOST_CMAKE_DIRS 0 Boost_DIR)
        endif()
    endif()
endif()

# Define the project name and version
project(advent VERSION 1.0 LANGUAGES "CXX")

# Find Boost
find_package(Boost REQUIRED COMPONENTS program_options)

if(Boost_FOUND)
    add_executable(advent)

    target_include_directories(advent PRIVATE ${Boost_INCLUDE_DIRS})
    target_link_libraries(advent PRIVATE Boost::program_options)

    #target_compile_options(advent PRIVATE -fsanitize=address -fno-omit-frame-pointer)
    #target_link_options(advent PRIVATE -fsanitize=address)

    # Include directories
    include_directories(include)
    set(CPP2_INCLUDE_DIR "$ENV{HOME}/src/cppfront/include" CACHE PATH
        "Path to cppfront's include/ directory (cpp2util.h etc.)")
    include_directories(${CPP2_INCLUDE_DIR})

    # Add subdirectory for the source files
    add_subdirectory(cpp2)
else()
    message(FATAL_ERROR "Boost not found!")
endif()

