#ifndef RENJU_FFI_HPP
#define RENJU_FFI_HPP

#include "renju.h"
#include <memory>
#include <stdexcept>
#include <string>
#include <string_view>

namespace renju {
namespace detail {
inline std::string take_response(char *result) {
    std::unique_ptr<char, decltype(&renju_string_free)> owner(result, renju_string_free);
    if (!owner) throw std::runtime_error("Renju SDK adapter failed");
    return std::string(owner.get());
}
}

class Session {
public:
    Session() : handle_(renju_session_new(), renju_session_free) {
        if (!handle_) throw std::runtime_error("Cannot create Renju SDK session");
    }

    // Exchange the shared session JSON envelope, including optional revision.
    std::string command(std::string_view request) {
        return detail::take_response(renju_session_command(handle_.get(), request.data(), request.size()));
    }

    // Return the analysis JSON, including the position revision and winning line.
    std::string find_vcf() const {
        return detail::take_response(renju_session_find_vcf(handle_.get()));
    }

private:
    std::unique_ptr<RenjuSession, decltype(&renju_session_free)> handle_;
};

inline std::string analyze(std::string_view request) {
    return detail::take_response(renju_analyze(request.data(), request.size()));
}
}

#endif
