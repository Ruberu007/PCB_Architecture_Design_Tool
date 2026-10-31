# Engineering accuracy review

Scope: controlled arithmetic vectors and uncertainty handling; no physical hardware testing and no battery runtime or RF performance claim.

## Independent power calculation

The isolated QA project contains records explicitly labeled **QA arithmetic vector**, entered as controlled inputs rather than product or manufacturer specifications. One 3.3 V load uses 100 mA typical and 300 mA peak; a 90% conversion stage consumes 1 mA quiescent from a 5 V source. These are test vectors, not measured monitoring-device values.

Independent oracle:

- Load typical: 3.3 V × 0.100 A = 0.330 W.
- Source typical: 0.330 W / 0.90 + 5 V × 0.001 A = 0.3716666666666667 W.
- Source peak: (3.3 V × 0.300 A) / 0.90 + 0.005 W = 1.1049999999999998 W.

Both exactly match the actual backend calculation within a 1e-9 relative tolerance. See power_calculation_review.json for original inputs, traces, outputs and assertions. This is a one-load calculation, not a verified whole-device budget. No product battery capacity was supplied; no runtime was invented. Before vector entry, the application returned null/UNKNOWN average and peak power. Unknown was not converted to zero or PASS.

## Manufacturer review

Independent primary-source checks, separate from the application's blocked AI component recommendation workflow:

- Sensirion's SHT40 product page identifies its supply range as 1.08–3.6 V and interface as I2C. This confirms the product-family claim only; exact orderable suffix and operating-condition qualification remain NOT_VERIFIED. Source: https://sensirion.com/products/catalog/SHT40 (Generic table).
- TI BQ24074 is explicitly listed in datasheet SLUS810N, revised October 2021. Section 8.3, printed page 10, gives the BQ24074 operating input range as 4.35–10.2 V. The document distinguishes this operating range from higher input withstand limits. Source: https://www.ti.com/lit/ds/symlink/bq24074.pdf . No exact ordering suffix or charge-current configuration was approved.
- The older SHT4x PDF URL could not be retrieved through the browsing tool. Its document-specific claims are NOT_VERIFIED; the accessible manufacturer product page is not silently substituted for a reviewed datasheet revision.

No selected physical component baseline exists for the primary QA product. Therefore voltage/current/interface compatibility of a complete product, throughput, RF integration, battery runtime and production readiness are BLOCKED/NOT_VERIFIED, not PASS.
