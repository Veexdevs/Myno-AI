import { LOGO_PATHS, LOGO_VIEWBOX } from './logo-paths';

/**
 * Myno AI brand mark — the four-pointed star split by a diagonal gap,
 * with four detached diagonal petals. Rebuilt from the official artwork
 * as six vector paths (IoU ≈ 0.98 vs. the original bitmap).
 */
export default function Logo() {
  return (
    <svg
      className="logo"
      viewBox={LOGO_VIEWBOX}
      role="img"
      aria-label="Myno AI"
    >
      {LOGO_PATHS.map((d, i) => (
        <path key={i} d={d} fill="#F5F5F5" />
      ))}
    </svg>
  );
}
