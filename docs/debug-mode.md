# Debug Mode

For the LSP server, set the `IWE_DEBUG` environment variable. In debug mode, IWE LSP will generate a detailed log file named `iwe.log` in the directory where you started it:

``` bash
export IWE_DEBUG=true; nvim
```

The MCP server (`iwec`) also reads `IWE_DEBUG`; with it set, debug logs go to stderr.

The CLI does not use `IWE_DEBUG`. Pass `-v 2` to an `iwe` command to print debug logs to stderr (`-v 1` prints info logs).

## When to Use Debug Mode

Including debug logs with your [issue](https://github.com/iwe-org/iwe/issues) report will help us resolve problems faster. Debug mode is useful when:

- Troubleshooting CLI command behavior
- Understanding document processing steps
- Diagnosing LSP server issues
- Reporting bugs or unexpected behavior
