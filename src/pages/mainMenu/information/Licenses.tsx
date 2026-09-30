import frontLicenseTxt from "../../../assets/licenses/npm-credits.txt?raw";
import backLicenseHtml from "../../../assets/licenses/CREDITS.html?raw";
import { TextViewer } from "./TextViewer";

export function FrontLicense({ close }: { close: () => void }) {
  return (
    <TextViewer close={close}>
      <pre className="whitespace-pre-wrap">{frontLicenseTxt}</pre>
    </TextViewer>
  );
}

export function BackLicense({ close }: { close: () => void }) {
  return (
    <TextViewer close={close}>
      <div dangerouslySetInnerHTML={{ __html: backLicenseHtml }} />
    </TextViewer>
  );
}
