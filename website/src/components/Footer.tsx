interface FooterProps {
  onOpenRelease: () => void;
}

export function Footer({ onOpenRelease }: FooterProps) {
  return (
    <footer>
      <a className="brand" href="#top">
        JettKit
      </a>
      <small>Designed by Gani Abi Saputra Van Sigu</small>
      <button type="button" className="release" onClick={onOpenRelease}>
        Release info
      </button>
    </footer>
  );
}
