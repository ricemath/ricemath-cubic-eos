Plan: add Ada Z_Alpha, Pressure_Alpha, Ln_Phi_Alpha (+mixture forms) to Alpha pkg from src/alpha.rs; shrink OPEN in tests/ada_function_coverage.rs; commit each step.
Added Pressure_Alpha/Z_Alpha/Ln_Phi_Alpha to Alpha pkg + replay tests in alpha_tests.adb; next build and run
Pure alpha trio builds; AUnit alpha OK (fugacity f32 'amount scaling' fails, not touched by me). Next: coverage test, commit, mixture_*_alpha
Added mixture alpha trio in Ada (not yet built); adding replay in alpha_tests.adb
Mixture alpha trio done+tested; OPEN=10. Next: saturation_pressure etc. (fugacity.rs)
Wrote Fugacity.Tangent_Plane_Distance/Stability_Test (building next)
Wrote ada/tests/stability_tests.adb (+run_tests registration); building
Stability_Test + Tangent_Plane_Distance done+tested (f64,f32). OPEN=8. Next: saturation_*
Wrote Saturation_Pressure/Z/Temperature in Fugacity; build+test next
Wrote pure_saturation_tests; building
Saturation trio done+tested f64/f32. OPEN=5 (ge_params, ge_ln_phi, bubble_pressure, dew_pressure, pt_flash_stable). Stopping soon; PARTIAL.
