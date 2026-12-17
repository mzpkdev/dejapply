/** A small, offline landscape for the application journal. */
export function Horizon() {
  return (
    <svg
      aria-hidden="true"
      viewBox="0 0 680 208"
      preserveAspectRatio="xMaxYMid slice"
      className="absolute inset-y-0 right-0 h-full w-[60%] [mask-image:linear-gradient(to_right,transparent,#000_35%)] [@media(max-height:600px)]:max-w-[30rem]"
    >
      <defs>
        <linearGradient id="sky" x2="0" y2="1">
          <stop stopColor="#f9d1a2" className="dark:[stop-color:#23314c]" />
          <stop offset=".58" stopColor="#ffedc5" className="dark:[stop-color:#815671]" />
        </linearGradient>
        <linearGradient id="water" x2="0" y2="1">
          <stop stopColor="#ffdfa1" className="dark:[stop-color:#ae7584]" />
          <stop offset="1" stopColor="#7eb5a5" className="dark:[stop-color:#254f60]" />
        </linearGradient>
        <path
          id="pine"
          d="M0 0l-4 14 2-1-6 12 4-2-7 14 5-2-8 16 6-2-9 16 15-3v10h4V62l14 3-8-16 6 2-9-17 6 3-7-14 4 2-6-12 2 1z"
        />
        <g id="grove">
          <use href="#pine" transform="translate(0 26) scale(.67)" />
          <use href="#pine" transform="translate(15 14) scale(.85)" />
          <use href="#pine" transform="translate(32 1)" />
          <use href="#pine" transform="translate(46 26) scale(.65)" />
          <use href="#pine" transform="translate(56 17) scale(.8)" />
        </g>
      </defs>
      <path fill="url(#sky)" d="M0 0h680v208H0z" />
      <circle cx="421" cy="89" r="63" fill="#ffdb8d" opacity=".35" className="dark:opacity-10" />
      <circle cx="421" cy="89" r="45" fill="#ff9750" className="dark:fill-[#ffe9b6]" />
      <path
        fill="#fff5d8"
        opacity=".7"
        className="dark:opacity-20"
        d="M111 45h186q-5-7-22-6-16-16-41-5-24-36-57-2-31-5-42 9zM453 59h136l-13-4q-12-11-34-5-18-23-44-2-14-2-23 6zM290 72h113l-21-5q-7-9-23-3-17-16-36 0-13 0-18 5z"
      />
      <path
        fill="#dfa777"
        className="dark:fill-[#624e6e]"
        d="M0 99L122 74l62 18 42-11 45 13 59-15 80 25 43-11 44 3 66-26 117-6v74H0z"
      />
      <path
        fill="#9eaa8d"
        className="dark:fill-[#424665]"
        d="M0 118L86 67l91 37 66-10 42 13 67-11 61 19 43-9 44-1 48-21 45 4 87-34v86H0z"
      />
      <path
        fill="#679786"
        className="dark:fill-[#2c4357]"
        d="M0 63q80-11 199 39l50 6 79 14 53 5 103-11 53-13 48-4 95-38v97H0z"
      />
      <path d="M0 125h680v83H0z" fill="url(#water)" />
      <path
        d="M397 127h45m-56 4h73m-49 5h24m-47 4h65m-45 5h24m-39 6h56m-36 8h20m-35 7h30m-20 11h20"
        stroke="#fff1bd"
        strokeWidth="2"
        strokeLinecap="round"
        opacity=".78"
      />
      <path
        d="M256 140h99m-25 6h31m-12 9h43m-120 12h72m116-33h77m-61 8h32m-64 17h47m-141 21h59m-10 13h92"
        stroke="#fef3cb"
        opacity=".6"
      />
      <g fill="#417966" className="dark:fill-[#203849]">
        <path d="M0 97l145 13 80 21 107 8H0zM680 95l-97 20-96 15h193z" />
        <use href="#grove" transform="translate(192 103) scale(.45)" />
        <use href="#grove" transform="translate(566 92) scale(.42)" />
        <use href="#grove" transform="translate(602 71) scale(.65)" />
      </g>
      <g fill="#245949" className="dark:fill-[#162e3e]">
        <path d="M0 115q82 2 161 32t129 19l90 42H0zM680 116q-89 40-146 45l-36 10 182 14z" />
        <use href="#grove" transform="translate(137 64) scale(1.33)" />
        <use href="#grove" transform="translate(207 114) scale(.77)" />
        <use href="#grove" transform="translate(249 136) scale(.5)" />
        <use href="#grove" transform="translate(551 112) scale(.75)" />
        <use href="#grove" transform="translate(601 52) scale(1.52)" />
      </g>
      <g fill="#113e37" className="dark:fill-[#102331]">
        <path d="M0 147q149 0 219 27t156 31l33 3H0zM680 134l-33 13-38 28-53 2-110 31h234z" />
        <use href="#grove" transform="translate(587 78) scale(1.64)" />
        <use href="#pine" transform="translate(656 5) scale(2.6)" />
        <use href="#grove" transform="translate(545 128) scale(.9)" />
        <use href="#pine" transform="translate(145 39) scale(2.4)" />
        <use href="#grove" transform="translate(176 109) scale(1.4)" />
      </g>
      <g
        stroke="#274438"
        strokeWidth="1.8"
        fill="none"
        strokeLinecap="round"
        className="dark:stroke-[#fff1ce]"
      >
        <path d="M309 38q6-1 10 4 1-6 8-8M338 25q4-1 7 3 2-5 5-5M348 47q4-1 7 3 2-5 6-5" />
      </g>
      <g transform="translate(452 136)">
        <path fill="#fff9de" d="M15 0v21H1z" />
        <path fill="#e47135" d="M17 5l9 16h-9z" />
        <path fill="#283f36" d="M0 23h29l-5 5H5z" />
        <path stroke="#28493b" opacity=".5" d="M3 30h25m-19 3h12" />
      </g>
    </svg>
  );
}
