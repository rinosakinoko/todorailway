// cssでバックグランドイメージを指定するやり方だと、viteのビルド時にパスが変わってしまい、画像が表示されなくなるので、svgを直接埋め込む方式に変更。
// affinityで作ったやつも、コードをここに直接埋め込んでね★ 保守性悪すぎる気もするけど
export function Yabane() {
  return (
    <div className="yabane">
      <svg
        width="100%"
        height="100%"
        viewBox="0 0 2100 1500"
        version="1.1"
        xmlns="http://www.w3.org/2000/svg"
        style={{
          fillRule: "evenodd",
          clipRule: "evenodd",
          strokeLinejoin: "round",
          strokeMiterlimit: 2,
        }}
      >
        <g transform="matrix(4.901531,0,0,1.079946,-4216.789174,198.069063)">
          <path
            d="M882.37,811.569L882.37,433.684L1074.519,210.577L1266.669,433.684L1266.669,811.569L1074.519,588.462L882.37,811.569Z"
            style={{ fill: "rgba(83, 183, 255, 0.5)" }}
          />
        </g>
      </svg>
    </div>
  );
}
