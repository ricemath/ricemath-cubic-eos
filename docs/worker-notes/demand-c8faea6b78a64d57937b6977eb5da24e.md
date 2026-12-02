Will read the repository plan, C API source, gate and lint configuration.
Will generate the C header from Rust declarations and add the requested gate steps.
Will exercise drift, parse-error and symbol-mismatch cases, restoring each change.
Will run the project gate and record validation results and any limits here.
Initial --check failed because the generator did not exist. Implemented parsing and detail signatures; corrected a Rust/C type-table mismatch found on the first run. Ruff now passes.
Node assertions passed for header drift (exit 1 and path), unknown export kind (exit 2 and exact line), malformed macro detail (exit 2), and invalid CLI input; all temporary mutations restored. Focused gate steps now build the libraries and compare symbols.
