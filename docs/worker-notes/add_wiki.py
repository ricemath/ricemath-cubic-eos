import re, sys
W = "https://en.wikipedia.org/wiki/"
M = {
 "alpha": ("Acentric factor", "Acentric_factor"),
 "batch": ("Single instruction, multiple data", "Single_instruction,_multiple_data"),
 "batch/kernel": ("Single instruction, multiple data", "Single_instruction,_multiple_data"),
 "envelope": ("Phase diagram", "Phase_diagram"),
 "eos": ("Cubic equations of state", "Cubic_equations_of_state"),
 "flash_energy": ("Enthalpy", "Enthalpy"),
 "flash": ("Flash evaporation", "Flash_evaporation"),
 "flash_stable": ("Gibbs free energy", "Gibbs_free_energy"),
 "fugacity": ("Fugacity", "Fugacity"),
 "mixing_ge": ("Activity coefficient", "Activity_coefficient"),
 "mixing": ("Combining rules", "Combining_rules"),
 "rachford_rice": ("Flash evaporation", "Flash_evaporation"),
 "residual": ("Departure function", "Departure_function"),
 "roots": ("Cubic equation", "Cubic_equation"),
 "volume": ("Molar volume", "Molar_volume"),
 "wilson": ("Vapor–liquid equilibrium", "Vapor%E2%80%93liquid_equilibrium"),
}
root = sys.argv[1]
for name, (title, slug) in M.items():
    path = f"{root}/src/{name}.rs"
    lines = open(path, encoding="utf-8").read().split("\n")
    out = []
    i = 0
    n = 0
    while i < len(lines):
        out.append(lines[i])
        m = re.match(r"^(\s*)///\s*# See also\s*$", lines[i])
        i += 1
        if m:
            ind = m.group(1)
            while i < len(lines) and lines[i].lstrip().startswith("///"):
                out.append(lines[i])
                i += 1
            out.append(f"{ind}///")
            out.append(f"{ind}/// Further reading: [{title}]({W}{slug}).")
            n += 1
    open(path, "w", encoding="utf-8").write("\n".join(out))
    print(name, n)
