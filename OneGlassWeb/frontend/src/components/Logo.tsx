/** Знак OneGlass: линза микроскопа и три спектра света (УФ, зелёный, красный). */
export default function Logo({ size = 28 }: { size?: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 32 32" aria-hidden="true">
      <circle cx="16" cy="16" r="14" fill="none" stroke="#2dd4bf" strokeWidth="2.5" />
      <g style={{ mixBlendMode: "screen" }}>
        <circle cx="12.4" cy="13.4" r="4.6" fill="#a78bfa" />
        <circle cx="19.6" cy="13.4" r="4.6" fill="#4ade80" />
        <circle cx="16" cy="19.6" r="4.6" fill="#f87171" />
      </g>
    </svg>
  );
}
