FROM alpine:3.25.1

ARG TERRAFORM_VERSION="1.17.1"

RUN apk add --no-cache curl unzip \
    && curl -sSf https://atlasgo.sh | sh \
    && curl -LO "https://releases.hashicorp.com/terraform/${TERRAFORM_VERSION}/terraform_${TERRAFORM_VERSION}_linux_amd64.zip" \
    && unzip "terraform_${TERRAFORM_VERSION}_linux_amd64.zip" \
    && mv terraform /usr/local/bin/ \
    && rm "terraform_${TERRAFORM_VERSION}_linux_amd64.zip"

COPY *.tf /tmp/atlas/

RUN terraform -chdir=/tmp/atlas providers mirror \
    -platform=linux_amd64 /opt/terraform/providers

COPY terraformrc /etc/terraformrc

ENV TF_CLI_CONFIG_FILE=/etc/terraformrc
