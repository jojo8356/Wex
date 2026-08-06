// Quality-lint function: sample_browser_benchmark_json.
pub fn sample_browser_benchmark_json() -> &'static str {
    r#"{
  "schema_version": "wex.browser-benchmark-run.v1",
  "harness": "index.html",
  "generated_at": "2026-08-05T00:00:00.000Z",
  "results": [
    {
      "name": "wex",
      "entrypoint": "index.html",
      "application_js": false,
      "metrics": {
        "browser_result": {
          "schema_version": "wex.browser-benchmark.v1",
          "component_name": "ProductCard",
          "tooling_js": true,
          "application_js": false,
          "metrics": {
            "navigation_start_ms": 0,
            "fcp_ms": 12.5,
            "lcp_ms": 24.5,
            "cls": 0,
            "long_task_count": 0,
            "host_adapter_download_ms": 8.5,
            "host_adapter_lazy_trigger": "pointerdown",
            "host_adapter_dom_patch_applied": true,
            "wasm_download_compile_instantiate_ms": 8.25,
            "wasm_lazy_trigger": "pointerdown"
          }
        },
        "dom_node_count": 12,
        "transfer_size_bytes": 1200,
        "application_transfer_estimate_bytes": 1100,
        "benchmark_tooling_total_bytes": 100,
        "critical_transfer_size_bytes": 600,
        "application_critical_transfer_estimate_bytes": 500,
        "benchmark_tooling_inline_script_bytes": 100,
        "post_fcp_transfer_size_bytes": 600,
        "encoded_body_size_bytes": 900,
        "request_count": 4,
        "critical_request_count": 2,
        "long_task_count": 0,
        "total_blocking_time_ms": 0,
        "fcp_ms": 12.5,
        "navigation_duration_ms": 30,
        "synthetic_interaction_latency_ms": 4.5
      },
      "summary": {
        "fcp_ms": {
          "samples": 3,
          "min": 11.8,
          "median": 12.5,
          "p95": 13.2,
          "max": 13.2
        },
        "total_blocking_time_ms": {
          "samples": 3,
          "min": 0,
          "median": 0,
          "p95": 0,
          "max": 0
        },
        "synthetic_interaction_latency_ms": {
          "samples": 3,
          "min": 3.8,
          "median": 4.5,
          "p95": 5.1,
          "max": 5.1
        }
      }
    },
    {
      "name": "manual-html-css",
      "entrypoint": "baselines/manual-html-css/index.html",
      "application_js": false,
      "metrics": {
        "browser_result": null,
        "dom_node_count": 12,
        "transfer_size_bytes": 700,
        "application_transfer_estimate_bytes": 700,
        "benchmark_tooling_total_bytes": 0,
        "critical_transfer_size_bytes": 500,
        "application_critical_transfer_estimate_bytes": 500,
        "benchmark_tooling_inline_script_bytes": 0,
        "post_fcp_transfer_size_bytes": 200,
        "encoded_body_size_bytes": 500,
        "request_count": 2,
        "critical_request_count": 2,
        "long_task_count": 0,
        "total_blocking_time_ms": 0,
        "fcp_ms": 10,
        "navigation_duration_ms": 20,
        "synthetic_interaction_latency_ms": null
      }
    },
    {
      "name": "vanilla-js-minimal",
      "entrypoint": "baselines/vanilla-js-minimal/index.html",
      "application_js": true,
      "metrics": {
        "browser_result": null,
        "dom_node_count": 12,
        "transfer_size_bytes": 850,
        "application_transfer_estimate_bytes": 850,
        "benchmark_tooling_total_bytes": 0,
        "critical_transfer_size_bytes": 650,
        "application_critical_transfer_estimate_bytes": 650,
        "benchmark_tooling_inline_script_bytes": 0,
        "post_fcp_transfer_size_bytes": 200,
        "encoded_body_size_bytes": 650,
        "request_count": 2,
        "critical_request_count": 2,
        "long_task_count": 0,
        "total_blocking_time_ms": 0,
        "fcp_ms": 11,
        "navigation_duration_ms": 22,
        "synthetic_interaction_latency_ms": 3.5
      }
    }
  ]
}"#
}

// Quality-lint function: sample_browser_benchmark_json_with_traces.
pub fn sample_browser_benchmark_json_with_traces() -> &'static str {
    r#"{
  "schema_version": "wex.browser-benchmark-run.v1",
  "harness": "index.html",
  "generated_at": "2026-08-05T00:00:00.000Z",
  "run_count": 1,
  "results": [
    {
      "name": "wex",
      "entrypoint": "index.html",
      "application_js": false,
      "metrics": {},
      "runs": [
        {
          "run_index": 1,
          "metrics": {
            "trace_file": "traces/wex-run-1.trace.json"
          }
        }
      ]
    },
    {
      "name": "manual-html-css",
      "entrypoint": "baselines/manual-html-css/index.html",
      "application_js": false,
      "metrics": {},
      "runs": [
        {
          "run_index": 1,
          "metrics": {
            "trace_file": "traces/manual-run-1.trace.json"
          }
        }
      ]
    },
    {
      "name": "vanilla-js-minimal",
      "entrypoint": "baselines/vanilla-js-minimal/index.html",
      "application_js": true,
      "metrics": {},
      "runs": [
        {
          "run_index": 1,
          "metrics": {
            "trace_file": "traces/vanilla-run-1.trace.json"
          }
        }
      ]
    }
  ]
}"#
}
