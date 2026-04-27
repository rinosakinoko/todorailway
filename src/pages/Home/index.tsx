import useDatabaseInitInfo from "../../logic/useDatabaseInitInfo/useDatabaseInitInfo";
import { NavLink } from "react-router";

export default function Home() {
  const { isReady, isFailed, errorMessage, isLoading } = useDatabaseInitInfo();
  if (isFailed) {
    return (
      <main>
        <p>Error initializing database</p>
        <p>{errorMessage}</p>
      </main>
    );
  }

  if (!isReady)
    return (
      <>
        <main>
          <p>{isLoading ? "Initializing database..." : "Database not ready"}</p>
        </main>
      </>
    );

  return (
    <main className="container">
      Free SVG Background by{" "}
      <a target="_blank" href="https://bgjar.com">
        BGJar
      </a>
      <nav>
        <NavLink to="/run">Run</NavLink>
        <NavLink to="/edit">Edit</NavLink>
        <NavLink to="/settings">Settings</NavLink>
      </nav>
    </main>
  );
}
