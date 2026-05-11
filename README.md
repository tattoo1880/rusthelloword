```shell
git init
git add .
git commit -m "Initial commit"
gh repo create --public --source=. --remote=origin
git push -u origin main
```