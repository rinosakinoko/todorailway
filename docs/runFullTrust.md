# 制限付き機能の使用の承認

> Package.appxmanifest ファイルで 1 つ以上の制限付き機能の使用が検出されました。以下に詳細情報を提供して、制限付き機能の使用の承認を要求する必要があります。できるだけ詳細な情報を含めてください。 詳細を表示
> これらの機能を宣言する必要がない場合や、誤って追加した場合は、Package.appxmanifest ファイルからこれらを削除し、更新されたパッケージをアップロードすることができます。

パートナーストアで上記のエラーが出て、`runFullTrust`を使用している旨が警告された場合の対処法

## なんで出るん？

ファイルシステムにアクセスする機能は制限されているから

## 対処法

以下を申請欄に記述しよう

> This app is built as a standard Windows desktop application. It requires the 'runFullTrust' capability to access the local file system for reading/writing user data and configuration files, and to utilize standard OS APIs necessary for its core functionalities.

> 本アプリは、標準的なWindowsデスクトップアプリケーションとして構築されています。ユーザーデータの読み書きや設定ファイルの保存、およびアプリの基本機能を実行するためにローカルファイルシステムや標準OS APIへアクセスする必要があるため、「runFullTrust」機能を必要とします。
