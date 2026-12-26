interface NavbarProps {
  onOpenRelease: () => void;
}

export function Navbar({ onOpenRelease }: NavbarProps) {
  return (
    <nav>
      <a href="#top" className="brand">
        <img width={30} src="assets/brand/jettkit.svg" alt="" />
        JettKit
      </a>
      <div className="links">
        <a href="#tools">Tools</a>
        <a href="#privacy">Privacy</a>
        <a href="#faq">FAQ</a>
      </div>
      <button type="button" className="pill release" onClick={onOpenRelease}>
        <img width={16} src="assets/icons/windows.svg" alt="" />
        For Windows
      </button>
    </nav>
  );
}
