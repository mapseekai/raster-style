/** Generated from the Raster Style v3 core JSON Schema. Run pnpm generate; do not edit. */

export type Continuous =
  | {
      mode: 'continuous';
      domain: 'data' | 'normalized';
      interpolation?: 'srgb' | 'linear_rgb';
      reverse?: boolean;
      under?: 'clamp' | string;
      over?: 'clamp' | string;
      /**
       * @minItems 2
       * @maxItems 4096
       */
      stops: [
        {
          value: number;
          color: string;
        },
        {
          value: number;
          color: string;
        },
        ...{
          value: number;
          color: string;
        }[]
      ];
    }
  | {
      mode: 'continuous';
      domain: 'normalized';
      interpolation?: 'srgb' | 'linear_rgb';
      reverse?: boolean;
      under?: 'clamp' | string;
      over?: 'clamp' | string;
      ramp: Ramp;
    };
export type NativeColormap =
  | ExactColormap
  | [
      [[number, number, ...number[]], [number, number, number, number, ...number[]]],
      ...[[number, number, ...number[]], [number, number, number, number, ...number[]]][]
    ];
export type Terrain =
  | {
      gradient?: 'horn';
      altitude?: number;
      z_factor?: number;
      vertical_unit?: 'metre' | 'foot';
      edge?: 'nodata';
      method: 'single';
      azimuth?: number;
    }
  | {
      gradient?: 'horn';
      altitude?: number;
      z_factor?: number;
      vertical_unit?: 'metre' | 'foot';
      edge?: 'nodata';
      method: 'multidirectional';
    };
export type PreOperation =
  | {
      op: 'gamma';
      value: number;
      channels?: 'r' | 'g' | 'b' | 'rg' | 'rb' | 'gb' | 'rgb';
    }
  | {
      op: 'sigmoidal';
      contrast: number;
      midpoint: number;
      channels?: 'r' | 'g' | 'b' | 'rg' | 'rb' | 'gb' | 'rgb';
    }
  | {
      op: 'saturation';
      value: number;
    };
export type PostOperation =
  | {
      op: 'gamma';
      value: number;
      channels?: 'r' | 'g' | 'b' | 'rg' | 'rb' | 'gb' | 'rgb';
    }
  | {
      op: 'sigmoidal';
      contrast: number;
      midpoint: number;
      channels?: 'r' | 'g' | 'b' | 'rg' | 'rb' | 'gb' | 'rgb';
    }
  | {
      op: 'brightness';
      value: number;
      channels?: 'r' | 'g' | 'b' | 'rg' | 'rb' | 'gb' | 'rgb';
    }
  | {
      op: 'contrast';
      value: number;
      channels?: 'r' | 'g' | 'b' | 'rg' | 'rb' | 'gb' | 'rgb';
    }
  | {
      op: 'saturation';
      value: number;
    }
  | {
      op: 'grayscale';
      method: 'luma' | 'average';
    }
  | {
      op: 'invert';
      channels?: 'r' | 'g' | 'b' | 'rg' | 'rb' | 'gb' | 'rgb';
    };
export type Statistics =
  | {
      scope: 'dataset' | 'mosaic' | 'viewport';
      accuracy: 'exact';
      /**
       * Immutable snapshot; scope and accuracy are required assertions. All data and execution dependencies must match.
       */
      ref?: string;
    }
  | {
      scope: 'dataset' | 'mosaic' | 'viewport';
      accuracy: 'sample';
      /**
       * Only with accuracy=sample; omitted sample_size resolves to 1000000 in the execution plan.
       */
      sample_size?: number;
      /**
       * Immutable snapshot; scope and accuracy are required assertions. All data and execution dependencies must match.
       */
      ref?: string;
    };

/**
 * Raster Style 3.0 composable core. Complete validation composes declared extension schemas and closes unevaluated top-level properties.
 */
export interface RasterStyle {
  version: '3.0';
  renderer: {
    /**
     * @minItems 1
     * @maxItems 3
     */
    bidx?: [number, ...number[]];
    expression?: string;
    language?: 'raster-expr/1';
    index?:
      | {
          name: 'ndvi';
          bindings: {
            red: number;
            nir: number;
          };
        }
      | {
          name: 'ndwi_mcfeeters';
          bindings: {
            green: number;
            nir: number;
          };
        }
      | {
          name: 'ndmi';
          bindings: {
            nir: number;
            swir: number;
          };
        }
      | {
          name: 'ndbi';
          bindings: {
            nir: number;
            swir: number;
          };
        }
      | {
          name: 'evi';
          bindings: {
            red: number;
            nir: number;
            blue: number;
          };
          parameters?: {
            g?: number;
            c1?: number;
            c2?: number;
            l?: number;
          };
        }
      | {
          name: 'savi';
          bindings: {
            red: number;
            nir: number;
          };
          parameters?: {
            l?: number;
          };
        };
  } & (
    | {
        color?: never;
        color_mapping?: never;
        colormap?: never;
        colormap_name?: never;
        renderer_invert?: boolean;
        strength?: never;
        terrain?: never;
        type: 'gray';
      }
    | {
        color?: never;
        color_mapping?: never;
        colormap?: never;
        colormap_name?: never;
        renderer_invert?: never;
        strength?: never;
        terrain?: never;
        type: 'rgb';
      }
    | {
        color: string;
        color_mapping?: never;
        colormap?: never;
        colormap_name?: never;
        renderer_invert?: never;
        strength?: never;
        terrain?: never;
        type: 'single_color';
      }
    | {
        color?: never;
        color_mapping?: Continuous | Discrete;
        colormap?: NativeColormap;
        colormap_name?: string;
        renderer_invert?: never;
        strength?: never;
        terrain?: never;
        type: 'pseudocolor';
      }
    | {
        color?: never;
        color_mapping?: Continuous | Discrete;
        colormap?: NativeColormap;
        colormap_name?: string;
        renderer_invert?: never;
        strength?: number;
        terrain: Terrain;
        type: 'shaded_relief';
      }
    | {
        color?: never;
        color_mapping?:
          | Exact
          | {
              mode: 'source';
            };
        colormap?: ExactColormap;
        colormap_name?: string;
        renderer_invert?: never;
        strength?: never;
        terrain?: never;
        type: 'categorized';
      }
    | {
        color?: never;
        color_mapping?: never;
        colormap?: never;
        colormap_name?: never;
        renderer_invert?: never;
        strength?: never;
        terrain: Terrain;
        type: 'hillshade';
      }
  );
  resampling?: {
    read?: 'nearest' | 'bilinear' | 'cubic' | 'cubic_spline' | 'lanczos' | 'average' | 'mode';
    reproject?: 'nearest' | 'bilinear' | 'cubic' | 'cubic_spline' | 'lanczos' | 'average' | 'mode';
  };
  stretch?:
    | {
        method: 'none';
        range_policy?: 'clamp' | 'transparent';
      }
    | {
        method: 'linear';
        range_policy?: 'clamp' | 'transparent';
        /**
         * @minItems 1
         * @maxItems 3
         */
        rescale: [[number, number, ...number[]], ...[number, number, ...number[]][]];
      }
    | {
        method: 'minmax';
        range_policy?: 'clamp' | 'transparent';
      }
    | {
        method: 'percentile';
        range_policy?: 'clamp' | 'transparent';
        /**
         * @minItems 2
         * @maxItems 2
         */
        percentiles: [number, number, ...number[]];
      }
    | {
        method: 'stddev';
        range_policy?: 'clamp' | 'transparent';
        stddev: number;
      }
    | {
        method: 'histogram_equalization';
        range_policy?: 'clamp' | 'transparent';
      }
    | {
        method: 'curve';
        range_policy?: 'clamp' | 'transparent';
        /**
         * @minItems 1
         * @maxItems 3
         */
        curves: [
          [
            [number, number, ...number[]],
            [number, number, ...number[]],
            ...[number, number, ...number[]][]
          ],
          ...[
            [number, number, ...number[]],
            [number, number, ...number[]],
            ...[number, number, ...number[]][]
          ][]
        ];
      };
  nodata?: number | 'nan';
  effects?: {
    /**
     * @minItems 1
     * @maxItems 64
     */
    color_formula?: [PreOperation, ...PreOperation[]];
    /**
     * @minItems 1
     * @maxItems 64
     */
    post_color_formula?: [PostOperation, ...PostOperation[]];
  };
  opacity?: number;
  calibration?:
    | {
        mode: 'none' | 'metadata';
      }
    | {
        mode: 'linear';
        /**
         * @minItems 1
         * @maxItems 64
         */
        coefficients: [
          {
            band: number;
            scale: number;
            offset: number;
          },
          ...{
            band: number;
            scale: number;
            offset: number;
          }[]
        ];
      };
  statistics?: Statistics;
  /**
   * Immutable versioned schema URLs. Declaration order does not define execution order.
   *
   * @maxItems 64
   */
  extensions?: string[];
  [k: string]: unknown;
}
export interface Ramp {
  name: string;
  revision?: string;
}
export interface Discrete {
  mode: 'discrete';
  domain: 'data';
  /**
   * @minItems 2
   * @maxItems 4097
   */
  breaks: [number, number, ...number[]];
  /**
   * @minItems 1
   * @maxItems 4096
   */
  colors: [string, ...string[]];
  boundary?: 'left_closed' | 'right_closed';
  outside_color?: string;
}
export interface ExactColormap {
  /**
   * @minItems 4
   * @maxItems 4
   *
   * This interface was referenced by `ExactColormap`'s JSON-Schema definition
   * via the `patternProperty` "^(0|-?[1-9][0-9]*)$".
   */
  [k: string]: [number, number, number, number, ...number[]];
}
export interface Exact {
  mode: 'exact';
  /**
   * @minItems 1
   * @maxItems 65536
   */
  entries: [
    {
      value: number;
      color: string;
    },
    ...{
      value: number;
      color: string;
    }[]
  ];
  fallback_color?: string;
}
