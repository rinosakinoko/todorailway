import { TextViewer } from "./TextViewer";
import privacyPolicyMd from "../../../assets/terms/PrivacyPolicy.md?raw";
import termsOfServiceMd from "../../../assets/terms/TermsOfService.md?raw";

export function PrivacyPolicy({ close }: { close: () => void }) {
  return (
    <TextViewer close={close}>
      <pre className="whitespace-pre-wrap">{privacyPolicyMd}</pre>
    </TextViewer>
  );
}

export function TermsOfService({ close }: { close: () => void }) {
  return (
    <TextViewer close={close}>
      <pre className="whitespace-pre-wrap">{termsOfServiceMd}</pre>
    </TextViewer>
  );
}
