# Specify the executable and list of source files
add_cpp2_file(advent cpp2util.cpp2 TRUE)
add_cpp2_file(advent AdventOfCode.cpp2 TRUE)
add_cpp2_file(advent Advent2024.cpp2 TRUE)
#add_cpp2_file(advent EC2026.cpp2 TRUE)
add_cpp2_file(advent Advent2026.cpp2 TRUE)
add_cpp2_file(advent days.cpp2 TRUE)
add_cpp2_file(advent grid.cpp2 TRUE)
add_cpp2_file(advent main.cpp2 FALSE)

add_subdirectory(aoc2024)
#add_subdirectory(ec2026)
add_subdirectory(aoc2026)

target_sources(advent PRIVATE FILE_SET CXX_MODULES BASE_DIRS ${CMAKE_CURRENT_SOURCE_DIR} FILES
                program_options.cpp)
target_sources(advent PRIVATE FILE_SET CXX_MODULES BASE_DIRS ${CMAKE_CURRENT_SOURCE_DIR} FILES
                parser.cpp)
