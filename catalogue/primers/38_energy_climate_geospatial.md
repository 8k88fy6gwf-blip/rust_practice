# Primer 38: Energy, Climate & Geospatial Computing — Grids, Weather, GIS & Sustainability

> Power-flow and grid optimization, storage and renewable integration, climate/weather data, raster and vector GIS, spatial indexes, satellite remote sensing, and Rust geospatial tooling.

---

## Roadmap and how to use this primer

| Stage | Focus | Pair with |
|---|---|---|
| 1 | Power system physics, AC/DC power flow, OPF, unit commitment | [Primer 31 — Mathematics & Numerical Computing](31_mathematics_numerical_computing.md) |
| 2 | Weather/climate data, reanalysis, NetCDF/GRIB, time series | [Primer 34 — Data Engineering](34_data_engineering_analytics.md) |
| 3 | GIS projections, raster/vector formats, spatial indexing | `ALG-81` |
| 4 | Remote sensing, sustainability metrics, geospatial Rust | [Primer 33 — Cloud & Platform](33_cloud_devops_platform_engineering.md) |

Energy and climate systems couple physics, optimization, and massive geospatial datasets. Validate units, coordinate reference systems (CRS), and scenario provenance carefully; policy decisions depend on data lineage.

## Power systems and grid optimization

AC power flow solves complex nodal equations `S_i = V_i * conj(sum_j Y_ij V_j)` for bus voltages given injections. The **DC approximation** linearizes around small angles: `P_ij ≈ (theta_i - theta_j)/x_ij`, enabling fast linear economic dispatch and contingency screening. **Optimal power flow (OPF)** minimizes generation cost subject to power balance, line thermal limits, and voltage/reactive constraints; AC-OPF is nonlinear nonconvex, solved by interior point or successive convex approximations.

**Unit commitment** adds binary on/off decisions with startup/shutdown costs, ramp rates, and minimum up/down times, typically solved with MILP. Economic dispatch uses merit order and marginal prices (locational marginal pricing with losses/constraints). Renewables introduce uncertainty: scenario optimization, stochastic/robust unit commitment, and reserve products. Energy storage arbitrage and frequency regulation are modeled with state-of-charge dynamics and efficiency roundtrips.

```rust
// DC power flow on a 2-bus network: P = B * theta (illustrative).
fn dc_flow(b_line: f64, injection: f64) -> (f64, f64) {
    // Bus 0 injection +p, bus 1 -p; angle difference = p / b_line
    let dtheta = injection / b_line;
    (dtheta, injection)
}
```

Smart grids add bus voltage/angle dynamics (swing equation), inverter-based resources, microgrid control, and state estimation from SCADA/PMU streams. Protection and N-1 contingency analysis are safety-critical; simulations must respect topology, limits, and islanding.

## Climate, weather, and environmental data

Numerical weather prediction solves primitive equations on grids via data assimilation (4D-Var, ensemble Kalman filters) and physics parameterizations. Public reanalysis datasets (ERA5, MERRA-2, NCEP) provide grids in NetCDF-4/HDF5 and GRIB2 formats; variables have units, accumulated intervals, and coordinate conventions that must be decoded carefully.

Climate analysis uses gridded temperature/precipitation, anomalies relative to baselines, radiative forcing, and scenario pathways (SSPs/RCPs). Downscaling and bias correction are modeling choices, not neutral preprocessing. Always record dataset version, grid resolution, time zone/calendar, aggregation method, and uncertainty bounds. Do not extrapolate beyond model validity; communicate uncertainty.

Energy-climate coupling: weather-driven load and renewable forecasts (wind power curves, solar irradiance), hydrology for hydro, extreme-event risk, and carbon accounting. Time-series feature engineering needs leakage-free train/validation splits and probabilistic forecast evaluation (CRPS, pinball loss).

## Geospatial computing

Coordinate reference systems describe ellipsoids and projections; transforming coordinates (WGS84 lat/lon to Web Mercator or UTM) changes distances/areas. Never compute areas or distances naively in degrees; use geodesic/equal-area projections or local metric CRS. Store points, lines, and polygons in GeoJSON/WKB/FlatGeobuf/GeoPackage; raster data in GeoTIFF/COG; vector tiles (MVT) for web delivery.

Spatial operations: bounding boxes, point-in-polygon, intersections/unions, buffering, line simplification/topology repair, and nearest-neighbor searches. Spatial indexes (`R-tree`/`STRtree`, quadtree, geohash/H3/S2) accelerate queries (`ALG-81`). Raster processing uses affine geotransforms, resampling, nodata masks, and overview pyramids; keep transformations explicit and avoid repeated lossy resampling. Cloud-optimized formats + range requests let tools query huge datasets efficiently.

Satellite remote sensing combines spectral bands/indices (NDVI, NDWI), cloud masking, atmospheric correction, and georeferencing. Handle orbit geometry, pixel footprint, and temporal compositing; validate against ground truth. H3/S2 hierarchical cells simplify spatial joins/aggregation across scales; choose resolution aware of data density.

## Rust ecosystem & crates

| Crate | Use |
|---|---|
| `geo` / `geo-types` | 2D/3D geometric primitives, algorithms, GeoJSON |
| `gdal` | Bindings to GDAL/OGR for raster/vector formats and reprojection |
| `proj` | Coordinate reference system transformations |
| `netcdf` / `hdf5` | Scientific array formats (validate crate API/version) |
| `arrow` / `polars` | Geotabular and time-series analytics |
| `h3o` | H3 hexagonal hierarchical geospatial indexing |
| `rstar` | R-tree / nearest-neighbor spatial indexes |
| `ndarray` | Gridded array math |
| `serde` / `geojson` | Spatial data serialization |

## Production concerns and reproducibility

- **Numerical:** validate power-flow convergence, check residual/balance errors, and report solver tolerances and units.
- **Geospatial:** test CRS roundtrips, area/distance accuracy, antimeridian/pole handling, and nodata semantics.
- **Climate:** pin dataset versions, document bias correction/downscaling, and report uncertainty; avoid cherry-picked baselines.
- **Sustainability:** measure energy/carbon intensity of computations and lifecycle effects; avoid greenwashing claims without accounting boundaries.
- **Testing:** golden geospatial fixtures, property tests on geometry invariants, and comparison against reference libraries (GDAL/PostGIS/PROJ).

## Hands-on exercises

1. Implement DC power flow and a simple economic dispatch; add line limits and check LMP-like duals.
2. Formulate and solve a small unit-commitment MILP with startups, ramps, and renewables.
3. Read NetCDF/GRIB weather grids, compute anomalies, and plot/aggregate them by basin/region.
4. Compare distance/area computation in degrees vs UTM/geodesic; write CRS roundtrip tests.
5. Build an R-tree spatial index and benchmark range queries on real polygons.
6. Compute NDVI from multi-band GeoTIFFs, mask clouds, and aggregate to H3 cells.

## Further reading

- [Rust `geo` documentation](https://docs.rs/geo/latest/geo/)
- [Rust `h3o` documentation](https://docs.rs/h3o/latest/h3o/)
- [GDAL documentation](https://gdal.org/en/stable/)
- [PROJ coordinate transformation documentation](https://proj.org/en/stable/)
- [Copernicus Climate Data Store](https://cds.climate.copernicus.eu/)
