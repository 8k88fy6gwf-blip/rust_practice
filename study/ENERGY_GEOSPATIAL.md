# Energy, Climate & Geospatial Computing — Active Recall Q&A Bank

Companion to [Primer 38 — Energy, Climate & Geospatial Computing](../catalogue/primers/38_energy_climate_geospatial.md). Covers power systems, grid optimization, climate/weather data, GIS, spatial indexes, remote sensing, and Rust tooling.

<details><summary>What is the DC power flow approximation?</summary>
A linearization of AC power flow for small angle differences where active power flow on a branch is proportional to angle difference divided by reactance: `P_ij ≈ (theta_i - theta_j)/x_ij`, ignoring losses and reactive power.
</details>

<details><summary>What does Optimal Power Flow minimize and constrain?</summary>
OPF minimizes generation cost (or emissions) subject to nodal power balance, branch thermal limits, voltage/reactive limits, and generator capability constraints; AC-OPF is nonlinear and nonconvex.
</details>

<details><summary>What is unit commitment and how does it differ from economic dispatch?</summary>
Unit commitment chooses which generators are on/off over time considering startup/shutdown costs, minimum up/down times, and ramps (a mixed-integer problem). Economic dispatch allocates output among already-committed units.
</details>

<details><summary>What is locational marginal pricing (LMP)?</summary>
The marginal cost of supplying one additional MW at a bus, equal to system energy price plus congestion and loss components derived from OPF dual variables.
</details>

<details><summary>What causes renewable integration challenges for power grids?</summary>
Variable and uncertain output (wind/solar), reduced inertia, ramp/ramping reserves, forecasting errors, and inverter dynamics affect frequency/voltage stability and require stochastic scheduling and reserves.
</details>

<details><summary>How is battery storage modeled in grid optimization?</summary>
With state-of-charge evolution `soc_{t+1} = soc_t + eta_c * charge_t - discharge_t/eta_d`, power/energy limits, no simultaneous charge/discharge, and terminal SOC constraints.
</details>

<details><summary>What is NetCDF/GRIB used for in climate and weather?</summary>
NetCDF-4/HDF5 stores multidimensional gridded scientific arrays with metadata; GRIB2 is a compact WMO format for weather forecast fields. Both need careful decoding of grids, units, and time intervals.
</details>

<details><summary>Why record dataset versions and baselines in climate analysis?</summary>
Reanalyses and scenarios are periodically updated and differ in resolution/assimilation. Baselines determine anomaly magnitudes; without provenance, results are not reproducible or comparable.
</details>

<details><summary>What is a coordinate reference system (CRS) and why does projection matter?</summary>
A CRS defines a datum, ellipsoid, and coordinate transformation. Distances/areas computed in geographic degrees are wrong; choose equal-area or local projected CRS or geodesic formulas.
</details>

<details><summary>What is geodesic distance and when is Euclidean planar distance acceptable?</summary>
Geodesic distance follows the ellipsoid surface (e.g., Vincenty/Karney algorithms). Planar Euclidean distance is acceptable only over small extents where projection distortion is negligible for the required accuracy.
</details>

<details><summary>What geospatial formats are used for web and analytics?</summary>
GeoJSON/WKB for vector interchange, FlatGeobuf/GeoPackage for efficient storage, GeoTIFF/COG for rasters, and MVT vector tiles for web maps.
</details>

<details><summary>What is the difference between raster and vector GIS data?</summary>
Raster represents a regular grid of cell values (elevation, imagery, NDVI) with geotransform/nodata masks; vector represents discrete geometries (points, lines, polygons) with attributes and topology.
</details>

<details><summary>How does an R-tree accelerate spatial queries?</summary>
It groups geometries by bounding boxes in a balanced tree; range queries prune subtrees whose bounding boxes do not intersect the query, and nearest-neighbor search uses bounding-box distance bounds.
</details>

<details><summary>What are H3 and S2 hierarchical spatial indexes used for?</summary>
They map coordinates to hierarchical cell IDs (hexagons for H3, quadtree cubes for S2) enabling fast spatial joins, aggregation, indexing, and consistent multi-resolution analysis.
</details>

<details><summary>What is NDVI and how is it computed from satellite imagery?</summary>
Normalized Difference Vegetation Index = `(NIR - Red) / (NIR + Red)` from near-infrared and red reflectance bands; healthy vegetation reflects more NIR and absorbs red.
</details>

<details><summary>Why is cloud masking necessary in optical remote sensing?</summary>
Clouds and shadows contaminate surface reflectance and NDVI; scene classification/QA masks and temporal compositing remove contaminated pixels before analysis.
</details>

<details><summary>What is the antimeridian problem in geospatial processing?</summary>
Polygons and bounding boxes crossing ±180° longitude can wrap incorrectly or appear inverted; algorithms must handle longitude wrapping or split geometries at the antimeridian.
</details>

<details><summary>Which Rust crates support geospatial work?</summary>
`geo`/`geo-types` for geometry and GeoJSON, `gdal` for raster/vector I/O, `proj` for CRS transforms, `h3o` for H3 indexing, `rstar` for R-trees, and `polars`/`arrow` for tabular analytics.
</details>

<details><summary>What validation should accompany an energy-system model?</summary>
Unit/balance checks, convergence residuals, comparison to historical dispatch/prices, N-1 contingency tests, and transparent assumptions/tolerances. Model outputs should not be framed as operational advice without engineering review.
</details>

<details><summary>What does sustainability accounting for computing entail?</summary>
Measuring energy use, carbon intensity of electricity, hardware embodied emissions, and lifetime utilization, and reporting clear boundaries/methodologies rather than vague environmental claims.
</details>
