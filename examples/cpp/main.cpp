#include "renju.hpp"
#include <iostream>
#include <stdexcept>
#include <string>

// This small console example reads the SDK's fixed cell array for display.
// Applications handling arbitrary JSON should use a JSON library.
void show_board(const std::string& response) {
    const auto start = response.find("\"cells\":[");
    if (start == std::string::npos) throw std::runtime_error("Missing board in SDK response");
    auto pos = start + std::string("\"cells\":[").size();
    std::cout << "    A B C D E F G H I J K L M N O\n";
    for (int y = 0; y < 15; ++y) {
        std::cout << (15 - y < 10 ? " " : "") << 15 - y << "  ";
        for (int x = 0; x < 15; ++x) {
            if (pos >= response.size() || response[pos] < '0' || response[pos] > '2')
                throw std::runtime_error("Invalid cell in SDK response");
            const char cell = response[pos++];
            std::cout << (cell == '1' ? 'X' : cell == '2' ? 'O' : '.') << ' ';
            const char delimiter = (x == 14 && y == 14) ? ']' : ',';
            if (pos >= response.size() || response[pos++] != delimiter)
                throw std::runtime_error("Invalid cell array in SDK response");
        }
        std::cout << 15 - y << '\n';
    }
}

int main(int argc, char** argv) {
    try {
        if (renju_abi_version() != 1) throw std::runtime_error("Unsupported SDK ABI");
        renju::Session session;
        auto run = [&](const std::string& operation, bool expected = true) {
            const auto reply = session.command("{\"revision\":null,\"operation\":" + operation + "}");
            if ((reply.find("\"ok\":true") != std::string::npos) != expected)
                throw std::runtime_error("Unexpected SDK response: " + reply);
            return reply;
        };
        if (argc > 1 && std::string(argv[1]) == "--check") {
            auto loaded = run(R"({"command":"loadNotation","text":"h8i9j10"})");
            if (loaded.find(R"("last_move":[9,5])") == std::string::npos)
                throw std::runtime_error("Unexpected last move");
            run(R"({"command":"play","at":[7,7]})", false);
            run(R"({"command":"inspectMove","at":[6,6]})");
            run(R"({"command":"getForbiddenPoints"})");
            run(R"({"command":"getPatterns"})");
            run(R"({"command":"undo"})");
            run(R"({"command":"redo"})");
            auto sgf = run(R"({"command":"exportSgf","standard":true})");
            if (sgf.find("B[hh]") == std::string::npos || sgf.find("W[ig]") == std::string::npos)
                throw std::runtime_error("SGF export missing moves");
            run(R"sgf({"command":"loadSgf","text":"(;FF[4]GM[4]SZ[15];B[hh];W[ig])","legacy":false,"index":0,"mainlineEnd":true})sgf");
            run(R"({"command":"loadNotation","text":"e8d8f8a1g8a2h10b1h9b2"})");
            const auto vcf = session.find_vcf();
            if (vcf.find(R"("status":"found")") == std::string::npos ||
                vcf.find(R"("pv":[{"at":[7,7],"stone":"Black"},{"at":[8,7],"stone":"White"},{"at":[7,8],"stone":"Black"}])") == std::string::npos)
                throw std::runtime_error("Expected H8 to start the winning line: " + vcf);
            show_board(loaded);
            std::cout << "Basic SDK checks passed.\n";
            return 0;
        }
        std::cout << "Renju SDK console sample. X = black, O = white.\n"
                  << "Enter notation such as h8i9, undo, redo, sgf, patterns, vcf, or quit.\n";
        show_board(run(R"({"command":"getSnapshot"})"));
        std::string line;
        while (std::cout << "> " && std::getline(std::cin, line) && line != "quit") {
            if (line == "vcf") {
                std::cout << session.find_vcf() << '\n';
                continue;
            }
            std::string operation;
            if (line == "undo" || line == "redo") operation = "{\"command\":\"" + line + "\"}";
            else if (line == "sgf") operation = R"({"command":"exportSgf","standard":true})";
            else if (line == "patterns") operation = R"({"command":"getPatterns"})";
            else {
                // Restrict input before embedding it into the JSON request.
                if (line.find_first_not_of("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 ,;") != std::string::npos) {
                    std::cout << "Invalid notation characters.\n";
                    continue;
                }
                operation = "{\"command\":\"loadNotation\",\"text\":\"" + line + "\"}";
            }
            const auto response = session.command("{\"revision\":null,\"operation\":" + operation + "}");
            if (response.find("\"ok\":true") == std::string::npos || line == "sgf" || line == "patterns")
                std::cout << response << '\n';
            else show_board(response);
        }
    } catch (const std::exception& error) {
        std::cerr << error.what() << '\n';
        return 1;
    }
}
