// A stage receives updates for every control its runtime netlist expressions read, including
// custom netlists; unused controls stay skipped.
#include "../Source/Channel/ChannelModel.h"

#include <cmath>
#include <cstdio>
#include <fstream>
#include <sstream>

using namespace tubechannel::channel;

static std::string slurp(const std::string& path)
{
    std::ifstream file(path);
    if (!file) throw std::runtime_error("missing netlist: " + path);
    std::stringstream text;
    text << file.rdbuf();
    return text.str();
}

int main(int argc, char** argv)
{
    if (argc < 2) return 2;
    const std::string dir = argv[1];
    NetlistSet nets;
    nets.mic = slurp(dir + "/mic.net"); nets.inst = slurp(dir + "/inst.net"); nets.tube = slurp(dir + "/tube.net");
    nets.preout = slurp(dir + "/preout.net"); nets.comp = slurp(dir + "/comp.net"); nets.det = slurp(dir + "/det.net");
    nets.eq1 = slurp(dir + "/eq1.net"); nets.eq2 = slurp(dir + "/eq2.net"); nets.eq3 = slurp(dir + "/eq3.net");
    nets.eq4 = slurp(dir + "/eq4.net"); nets.out = slurp(dir + "/out.net"); nets.psu = slurp(dir + "/psu.net");
    // The shipped eq1 reads no runtime control; make a custom one that reads MASTER.
    nets.eq1 += "\nRQA COUT 0 {1Meg+MASTER*1Meg}\n";

    ChannelModel m;
    ChannelControls c;
    c.master = 0.2;
    m.setControls(c);
    m.prepare(48000.0, nets, 1, false);
    const double before = m.eq1.nl.params.at("MASTER");
    for (int i = 0; i < 1024; ++i) m.process(0.0, 0.0);
    c.master = 0.9;
    m.setControls(c);
    for (int i = 0; i < 4096; ++i) m.process(0.0, 0.0);
    const double after = m.eq1.nl.params.at("MASTER");
    const double ohms = m.eq1.nl.vars.back().expr->eval(m.eq1.nl.params);
    const bool ok = std::fabs(before - 0.2) < 1e-9 && after > 0.85 && ohms > 1.8e6;
    std::printf("eq1 MASTER %.3f -> %.3f, runtime resistor %.1f ohm: %s\n", before, after, ohms, ok ? "PASS" : "FAIL");
    return ok ? 0 : 1;
}
