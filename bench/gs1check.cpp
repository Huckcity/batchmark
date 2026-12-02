#include "gs1encoders.hpp"
#include <iostream>
#include <string>

int main(int argc, char **argv) {
    if (argc < 2) {
        std::cerr << "usage: gs1check '(01)....(10)...'\n";
        return 2;
    }
    try {
        gs1encoders::GS1Encoder enc;
        enc.set_permit_unknown_ais(false);
        enc.set_ai_data_str(argv[1]);
        std::cout << "OK\t" << enc.ai_data_str() << "\n";
        return 0;
    } catch (const gs1encoders::GS1EncoderException &e) {
        std::cout << "ERR\t" << e.what() << "\n";
        return 1;
    }
}
