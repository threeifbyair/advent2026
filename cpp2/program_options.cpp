module;
#include <boost/program_options.hpp>
export module program_options;
namespace boost::program_options {
    export using boost::program_options::options_description;
    export using boost::program_options::value;
    export using boost::program_options::variables_map;
    export using boost::program_options::bool_switch;
    export using boost::program_options::command_line_parser;
    export using boost::program_options::notify;
    export using boost::program_options::parse_command_line;
    export using boost::program_options::store;
}

namespace {
    // Force this TU to reference boost::any_cast's internal ADL
    // operator== (boost::typeindex::type_index_facade::operator==).
    // Without this, Clang's combined `-c ... -fmodule-output=` build
    // (what CMake's Ninja generator always uses) produces a "reduced"
    // BMI that strips that operator since this TU doesn't otherwise use
    // it, which breaks any importer that calls po::value<T>(...) /
    // po::notify(...) (both use boost::any internally). This is a known
    // Clang modules regression -- llvm/llvm-project#218246, fixed by
    // #219145 but not yet in any released Clang (will ship in 24.1.0).
    [[maybe_unused]] bool cpp2_force_any_cast_adl(boost::any const& a) {
        return boost::any_cast<int>(&a) != nullptr;
    }
}
